/*
Baum aufbauen
root - 1. Karte - 2. Karte ... - 7. Karte
Pro Karte: len, id, min, max, avg score, positions of next cards
*/

use core::f32;
use std::{fmt::Write, fs::File, sync::{Arc, Mutex}, thread, time::Duration, vec};

use factorial::Factorial;
use fantasy_realms::deck::{Cards, Hand, ALL_CARDS};
use file_offset::FileExt;
use indicatif::{ProgressBar, ProgressDrawTarget, ProgressState, ProgressStyle};
use num_bigint::BigUint;

const COMBINATIONS_FILE: &str = "combinations.db";
const HAND_SIZE: usize = 7;

pub struct Node {
    id: Option<Cards>,
    min: f32,
    max: f32,
    avg: f32,
    next: Vec<usize>
}

impl Node {
    fn new(id: Option<Cards>, next: Vec<(usize, Node)>) -> Self {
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

fn get_node(out: &File, addr: usize, hand: &Vec<Cards>, is_necro: bool, progress: &Arc<Mutex<u64>>, i: u8) -> Result<(usize, usize, Node), String> {
    let card = Cards::try_from(i)?;
    let hand_clone = [
        hand.clone(),
        vec![card]
    ].concat();
    let mut curr_addr = addr;
    let node = if hand_clone.len() < HAND_SIZE {
        let (next, new_addr) = get_next(out, i + 1, curr_addr, &hand_clone, is_necro || card == Cards::FR28, progress)?;
        curr_addr = new_addr;
        Node::new(Some(card), next)
    } else if is_necro && hand_clone.len() <= HAND_SIZE {
        // Necromancer present -> choose from all
        let next = (0..ALL_CARDS.len() as u8)
            .map(|i| Cards::try_from(i).map(|c| (i, c)))
            .collect::<Result<Vec<_>, String>>()
            .and_then(|next| {
                next.iter()
                    .filter(|(_, c)| !hand_clone.contains(c))
                    .map(|(i, c)| {
                        get_node(out, curr_addr, &[hand_clone.clone(), vec![*c]].concat(), is_necro, progress, *i)
                    })
                    .collect::<Result<Vec<_>, String>>()
            })?;
        curr_addr = next.last().map(|(addr, _, _)| *addr).unwrap_or(curr_addr);
        Node::new(Some(card), next.into_iter().map(|(_, node_addr, node)| (node_addr, node)).collect::<Vec<_>>())
    } else {
        // leaf
        let mut final_hand = Hand::new(&hand_clone);
        let actions = final_hand.suggest_actions();
        let (score, _details) = final_hand.score(actions);

        let mut p = progress.lock().map_err(|e| e.to_string())?;
        *p += 1u64;

        Node::new_leaf(card, score as f32)
    };
    let node_addr = curr_addr;
    curr_addr += out.write_offset(&node.as_bytes(), curr_addr as u64).map_err(|e| e.to_string())?;
    Ok::<(usize, usize, Node), String>((curr_addr, node_addr, node))
}

fn get_next(out: &File, start: u8, start_addr: usize, hand: &Vec<Cards>, is_necro: bool, progress: &Arc<Mutex<u64>>) -> Result<(Vec<(usize, Node)>, usize), String> {
    let end = (ALL_CARDS.len() - HAND_SIZE + hand.len()) as u8;
    let mut curr_addr = start_addr;
    Ok(((start..end).map(|i| {
        let node = get_node(out, curr_addr, hand, is_necro, progress, i);
        curr_addr = *node.as_ref().map(|(addr, _, _)| addr).unwrap_or(&curr_addr);
        node.map(|(_, node_addr, node)| (node_addr, node))
    }).collect::<Result<Vec<_>, String>>()?, curr_addr))
}

pub fn build_tree(out: &File, progress: &Arc<Mutex<u64>>) -> Result<(), String> {
    let addr = Node {
        id: None,
        avg: 0.0,
        max: 0.0,
        min: 0.0,
        next: (0..ALL_CARDS.len()).collect()
    }.len_bytes();

    let mut hand: Vec<Cards> = vec![];
    let root = Node::new(None, get_next(out, 0, addr as usize, &mut hand, false, &progress)?.0);

    out.write_offset(&root.as_bytes(), 0).map_err(|e| e.to_string())?;

    Ok::<(), String>(())
}

fn main() -> Result<(), String> {
    let progress_value = Arc::new(Mutex::new(1u64));
    let show_progress_value = progress_value.clone();

    let progress_thread = thread::spawn(move || {
        let n = BigUint::from(ALL_CARDS.len());
        let k = BigUint::from(HAND_SIZE);
        let combins = (n.factorial() / (k.factorial() * (n - k).factorial())).to_u64_digits()[0];
        let pb = ProgressBar::new(combins);

        pb.set_style(ProgressStyle::with_template("[{elapsed_precise}] [{wide_bar:.cyan/blue}] {pos}/{len} ({eta})")
            .unwrap()
            .with_key("eta", |state: &ProgressState, w: &mut dyn Write| {
                write!(w, "{:.0}m", state.eta().as_secs_f32() / 60.0)
                    .unwrap_or_else(|e| eprintln!("error writing progress bar: {}", e.to_string()));
            })
            .progress_chars("#>-"));
        pb.set_draw_target(ProgressDrawTarget::stdout());
        loop {
            match show_progress_value.lock() {
                Ok(value) => {
                    pb.set_position(*value);
                    if *value == 0u64 {
                        pb.finish_with_message("done");
                        break;
                    }
                },
                Err(e) => eprintln!("error in I/O thread: {}", e.to_string())
            }
            thread::sleep(Duration::from_millis(50));
        }
    });

    let file = File::create(COMBINATIONS_FILE).map_err(|e| e.to_string()).map_err(|e| e.to_string())?;
   
    build_tree(&file, &progress_value)?;
    
    *progress_value.lock().map_err(|e| e.to_string())? = 0;
    progress_thread.join()
        .map_err(|_| String::from("error joining progress thread"))
}