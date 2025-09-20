/*
Baum aufbauen
root - 1. Karte - 2. Karte ... - 7. Karte
Pro Karte: len, id, min, max, avg score, positions of next cards
*/

use core::f32;
use std::{fmt::{Debug, Write}, fs::File, sync::Arc, thread, time::Duration, vec};

use factorial::Factorial;
use fantasy_realms::deck::{Cards, Hand, ALL_CARDS};
use file_offset::FileExt;
use indicatif::{ProgressBar, ProgressDrawTarget, ProgressState, ProgressStyle};
use num_bigint::BigUint;
use tokio::{sync::{Mutex, Notify, RwLock}, task::JoinHandle};
use tracing::{debug_span, level_filters::LevelFilter, Instrument};
use tracing_subscriber::{fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt, Layer};

const COMBINATIONS_FILE: &str = "combinations.db";
const HAND_SIZE: usize = 7;
const WORKER_COUNT: u8 = 4;

macro_rules! trace {
    ($msg:expr => $blk:block) => {
        {
            let start = std::time::SystemTime::now();
            let span = debug_span!($msg);
            let res = async $blk.instrument(span).await;
            let end = std::time::SystemTime::now();
            let time = end.duration_since(start).unwrap().as_millis();

            if time > 1000 {
                println!("took a wee bit long: {} [{time}ms]", $msg);
            }

            res
        }
    };
}

pub struct Node {
    id: Option<Cards>,
    min: f32,
    max: f32,
    avg: f32,
    next: Vec<usize>
}

impl Debug for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?} [{}-{}:{}]", self.id, self.min, self.max, self.avg)?;

        for addr in self.next.iter() {
            write!(f, "\n    {addr:#08X}")?;
        }

        Ok(())
    }
}

impl Node {
    fn new(id: Option<Cards>, next: &[(usize, Node)]) -> Self {
        Node {
            id,
            avg: next.iter().fold(0.0, |sum, n| sum + n.1.avg) / f32::from(next.len() as u16),
            max: next.iter().fold(0.0, |max, n| if n.1.max > max { n.1.max } else { max }),
            min: next.iter().fold(f32::MAX, |min, n| if n.1.min < min { n.1.min } else { min }),
            next: next.iter().map(|n| n.0).collect()
        }
    }

    fn new_leaf(id: Cards, score: f32) -> Self {
        Node {
            id: Some(id),
            avg: score,
            max: score,
            min: score,
            next: vec![]
        }
    }

    fn len_bytes(&self) -> u16 {
        (size_of::<u16>() + size_of::<u8>() + 3 * size_of::<f32>() + self.next.len() * size_of::<usize>()) as u16
    }

    fn as_bytes(&self) -> Vec<u8> {
        [
            [
                self.len_bytes().to_le_bytes().as_slice(),
                self.id.map(Cards::as_bytes).unwrap_or([255]).as_slice(),
                self.min.to_le_bytes().as_slice(),
                self.max.to_le_bytes().as_slice(),
                self.avg.to_le_bytes().as_slice()
            ].concat(),
            self.next.iter().map(|n| n.to_le_bytes()).collect::<Vec<_>>().concat()
        ].concat()
    }
}

struct StackItem {
    hand: Vec<Cards>,
    is_necro: bool,
    parent: Option<Arc<StackItem>>,
    next: Arc<Mutex<Vec<(usize, Node)>>>,
    to_process: Arc<RwLock<Option<u8>>>,
    processing_done: Arc<Notify>,
    index: u8
}

struct StateInfo {
    out: File,
    progress: u64,
    address: usize,
    all_done: bool
}

#[allow(dead_code)]
async fn get_node(state_info: &Mutex<StateInfo>, hand: &[Cards], is_necro: bool, i: u8) -> Result<(usize, Node), String> {
    let card = Cards::try_from(i)?;
    let hand_clone = [
        hand,
        &[card]
    ].concat();
    let node = if hand_clone.len() < HAND_SIZE {
        let next = Box::pin(get_next(state_info, i + 1, &hand_clone, is_necro || card == Cards::FR28)).await?;

        Node::new(Some(card), &next)
    } else if is_necro && hand_clone.len() <= HAND_SIZE {
        // Necromancer present -> choose from all
        let mut next = vec![];
        for i in 0..ALL_CARDS.len() as u8 {
            let card = Cards::try_from(i)?;
            
            if hand.contains(&card) {
                continue;
            }

            let node = Box::pin(get_node(state_info, &[hand_clone.clone(), vec![card]].concat(), is_necro, i)).await?;

            next.push(node);
        }

        Node::new(Some(card), &next)
    } else {
        // leaf
        let mut final_hand = Hand::new(&hand_clone);
        let actions = final_hand.suggest_actions();
        let (score, _details) = final_hand.score(actions);
        let mut state_lock = state_info.lock().await;

        state_lock.progress += 1;

        Node::new_leaf(card, score as f32)
    };

    let mut state_lock = state_info.lock().await;
    let node_addr = state_lock.address;

    state_lock.address = state_lock.out.write_offset(&node.as_bytes(), node_addr as u64).map_err(|e| e.to_string())?;
    
    Ok::<(usize, Node), String>((node_addr, node))
}

#[allow(dead_code)]
async fn get_next(state_info: &Mutex<StateInfo>, start: u8, hand: &[Cards], is_necro: bool) -> Result<Vec<(usize, Node)>, String> {
    let end = (ALL_CARDS.len() - HAND_SIZE + hand.len()) as u8;
    let mut next = vec![];

    for i in start..end {
        let node = get_node(state_info, hand, is_necro, i).await?;

        next.push(node)
    }

    Ok(next)
}

fn get_next_for_stack(item: Arc<StackItem>) -> Result<Vec<Arc<StackItem>>, String> {
    let mut hand_size = HAND_SIZE;

    if item.is_necro {
        hand_size += 1;
    }

    let end = (ALL_CARDS.len() - hand_size + item.hand.len()) as u8;
    let mut next = vec![];

    for i in item.index..end {
        let card = Cards::try_from(i)
            .map_err(|e| format!("get_next_for_stack: error converting index {i} to a card: {e}"))?;
        let new_item = Arc::new(StackItem {
            hand: [
                item.hand.clone(),
                vec![card]
            ].concat(),
            index: i + 1,
            is_necro: item.is_necro || card == Cards::FR28,
            parent: Some(item.clone()),
            next: Arc::new(Mutex::new(vec![])),
            to_process: Arc::new(RwLock::new(None)),
            processing_done: Arc::new(Notify::new())
        });

        next.push(new_item)
    }

    Ok(next)
}

async fn persist_node(node: Node, parent: Option<Arc<StackItem>>, state_info: &Arc<RwLock<StateInfo>>) -> Result<(), String> {
    let node_addr = trace!("state_info.write" => {
        let mut state_lock = state_info.write().await;
        let node_addr = if parent.is_some() {
            state_lock.address
        } else {
            // only root has no parent -> all done, write to 0
            state_lock.all_done = true;
            0
        };

        //println!("persisting {:#08X}:\n  {:?}", node_addr, &node);

        state_lock.address += state_lock.out.write_offset(&node.as_bytes(), node_addr as u64)
            .map_err(|e| format!("persist_node: error writing to file: {e}"))?;
        state_lock.progress += 1;

        Ok::<usize, String>(node_addr)
    })?;
    
    if let Some(parent) = parent {
        trace!("parent.next.lock" => {
            parent.next.lock().await.push((node_addr, node))
        });

        let to_process = trace!("parent.to_process.write" => {
            let mut to_process_lock = parent.to_process.write().await;
            let new_value = to_process_lock.unwrap() - 1;

            // can't be none, because is set when next are pushed to stack
            *to_process_lock = Some(new_value);

            new_value
        });

        if to_process == 0 {
            parent.processing_done.notify_waiters();
        }
    }

    Ok(())
}

async fn worker(stack: Arc<Mutex<Vec<Arc<StackItem>>>>, state_info: Arc<RwLock<StateInfo>>, worker_index: u8) -> Result<(), String> {
    loop {
        // pop last item from stack
        let opt_item = trace!("stack.lock" => {
            stack.lock().await.pop().clone()
        });

        let Some(item) = opt_item else {
            let all_done = trace!("state_info.read" => {
                state_info.read().await.all_done
            });

            if all_done {
                println!("worker #{worker_index}: done");
                break;
            }

            println!("worker #{worker_index} has nothing to do");
            thread::sleep(Duration::from_millis(1));

            continue;
        };

        if (!item.is_necro && item.hand.len() == HAND_SIZE) || (item.is_necro && item.hand.len() == HAND_SIZE + 1) {
            // hand full -> leaf
            let card = Cards::try_from(item.index)
                .map_err(|e| format!("worker: error converting index {} to a card: {}", item.index, e))?;
            let mut final_hand = Hand::new(&item.hand);
            let actions = final_hand.suggest_actions();
            let (score, _details) = final_hand.score(actions);
            let node = Node::new_leaf(card, score as f32);

            persist_node(node, item.parent.clone(), &state_info).await
                .map_err(|e| format!("worker: error persisting node: {e}"))?;

            continue;
        }
        
        if let Some(tp) = trace!("item.to_process.read" => {
            *item.to_process.read().await
        }) {
            // wait for all of next to be processed
            if tp != 0 {
                item.processing_done.notified().await
            }
            // all processed -> create node
            let card = Cards::try_from(item.index)
                .map_err(|e| format!("worker: error converting index {} to a card: {}", item.index, e))?;
            let node = trace!("item.next.lock" => {
                Node::new(Some(card), &item.next.clone().lock().await)
            });

            persist_node(node, item.parent.clone(), &state_info).await
                .map_err(|e| format!("worker: error persisting node: {e}"))?;
        } else {
            // next not loaded -> push next to stack
            let mut next = get_next_for_stack(item.clone())
                .map_err(|e| format!("worker: error getting next stack items: {e}"))?;

            trace!("item.to_process.write" => {
                *item.to_process.write().await = Some(next.len() as u8);
            });

            trace!("stack.lock" => {
                let mut stack_lock = stack.lock().await;

                stack_lock.push(item.clone());
                stack_lock.append(&mut next);
            });
        };
    }

    Ok(())
}

async fn build_tree(state_info: Arc<RwLock<StateInfo>>) -> Result<(), String> {
    let addr = Node {
        id: None,
        avg: 0.0,
        max: 0.0,
        min: 0.0,
        next: (0..ALL_CARDS.len()).collect()
    }.len_bytes();

    let stack: Arc<Mutex<Vec<Arc<StackItem>>>> = Arc::new(Mutex::new(vec![
        Arc::new(StackItem {
            hand: vec![],
            index: 0,
            is_necro: false,
            next: Arc::new(Mutex::new(vec![])),
            parent: None,
            to_process: Arc::new(RwLock::new(None)),
            processing_done: Arc::new(Notify::new())
        })
    ]));

    trace!("state_info.write" => {
        state_info.write().await.address = addr as usize;
    });

    let join_handles: Vec<(u8, JoinHandle<_>)> = (0..WORKER_COUNT).map(|i| {
        let stack_clone = stack.clone();
        let state_info_clone = state_info.clone();
        (i, tokio::spawn(async move {
            worker(stack_clone, state_info_clone, i).await
                .map_err(|e| format!("error in worker: {e}"))
        }))
    }).collect();

    for (i, h) in join_handles {
        match h.await {
            Ok(res) => if let Err(e) = res {
                println!("worker #{i} returned an error: {e}");
            },
            Err(e) => {
                println!("worker #{i} returned unexpectedly: {e}");
            }
        }
    }

    Ok::<(), String>(())
}

#[tokio::main]
async fn main() -> Result<(), String> {
    let console_layer = console_subscriber::spawn();
    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_line_number(true)
        .with_thread_ids(true)
        .with_span_events(FmtSpan::CLOSE)
        .with_ansi(false)
        .compact()
        .with_filter(LevelFilter::DEBUG);

    tracing_subscriber::registry()
        .with(console_layer)
        .with(fmt_layer)
        .try_init()
        .expect("could not init tracing");

    let file = File::create(COMBINATIONS_FILE).map_err(|e| e.to_string()).map_err(|e| e.to_string())?;
    let state_info = Arc::new(RwLock::new(StateInfo {
        address: 0,
        out: file,
        progress: 1u64,
        all_done: false
    }));
    let show_progress_value = state_info.clone();

    let progress_thread = tokio::spawn(async move {
        let n = BigUint::from(ALL_CARDS.len());
        let k = BigUint::from(HAND_SIZE);
        let combins = (n.factorial() / (k.factorial() * (n - k).factorial())).to_u64_digits()[0];
        let pb = ProgressBar::new(combins);

        pb.set_style(ProgressStyle::with_template("[{elapsed_precise}] [{wide_bar:.cyan/blue}] {pos}/{len} ({eta})")
            .unwrap()
            .with_key("eta", |state: &ProgressState, w: &mut dyn Write| {
                write!(w, "{:.0}m", state.eta().as_secs_f32() / 60.0)
                    .unwrap_or_else(|e| eprintln!("error writing progress bar: {e}"));
            })
            .progress_chars("#>-"));
        pb.set_draw_target(ProgressDrawTarget::stderr());
        loop {
            let value = show_progress_value.read().await.progress;

            pb.set_position(value);
            if value == 0u64 {
                pb.finish_with_message("done");
                break;
            }

            thread::sleep(Duration::from_millis(50));
        }
    });
   
    if let Err(e) = build_tree(state_info.clone()).await {
        eprintln!("error building tree: {e}");
    }
    
    trace!("state_info.write" => {
        state_info.write().await.progress = 0;
    });

    progress_thread.await
        .map_err(|_| String::from("error joining progress thread"))?;

    Ok(())
}