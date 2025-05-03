use fantasy_realms::{combinations, deck::{Actions, Hand, ScoreDetails}, tests::{Test, TESTS}};
use rocket::serde::json::Json;
use serde::Serialize;


#[derive(Serialize)]
struct ScoreResponse {
    score: i32,
    cards: Vec<ScoreDetails>
}

#[derive(Serialize)]
struct ErrorResponse {
    errors: Vec<&'static str>
}

#[derive(Serialize)]
struct TestResult {
    test: &'static Test,
    score: i32
}

#[derive(Serialize)]
struct TestsResponse {
    success: Vec<TestResult>,
    failure: Vec<TestResult>
}

#[derive(Serialize)]
struct CombinationsResponse {
    combinations: Vec<String>,
    next: String
}

impl CombinationsResponse {
    fn new(value: &Vec<String>, max: Option<usize>) -> Self {
        CombinationsResponse {
            combinations: value.to_owned(),
            next: String::from("../combinations?start=") 
                + value.last().unwrap_or(&String::from("0,1,2,3,4,5,6"))
                + &max.map(|m| String::from("&max=") + &m.to_string()).unwrap_or_default()
        }
    }
}

#[macro_use] extern crate rocket;

#[get("/")]
fn index() -> &'static str {
    "Hello, world!"
}

#[get("/score?<hand>")]
fn get_score(hand: &str) -> Result<Json<ScoreResponse>, Json<ErrorResponse>> {
    let parts: Vec<&str> = hand.split(' ').filter(|s| s.len() > 0).collect();
    if parts.len() < 1 {
        return Result::Err(Json(ErrorResponse { errors: vec!["there must be a hand"] }));
    }
    let card_ids: Vec<&str> = parts[0].split(',').collect();
    let mut hand = Hand::parse(card_ids);
    let mut actions: Vec<Actions> = vec![];
    if parts.len() == 2 {
        actions = parts[1].split(',').into_iter().map(|action| Actions::from(action)).collect();
    }
    if let Err(errors) = hand.validate(&actions) {
        return Result::Err(Json(ErrorResponse { errors }));
    }
    let score = hand.score(actions);
    return Result::Ok(Json(ScoreResponse {
        score: score.0,
        cards: score.1
    }));
}

#[get("/tests")]
fn get_tests() -> Json<TestsResponse> {
    let res = TESTS.iter().map(|t| TestResult {
        test: t,
        score: match get_score(t.hand.replace('+', " ").as_str()) {
            Ok(Json(ScoreResponse { score, cards: _ })) => score,
            _ => 0
        }
    }).partition(|t| t.score == t.test.expected);
    Json(TestsResponse {
        success: res.0,
        failure: res.1
    })
}

#[get("/combinations?<start>&<max>")]
fn get_combinations(start: Option<&str>, max: Option<usize>) -> Result<Json<CombinationsResponse>, Json<ErrorResponse>> {
    let mut parsed: Vec<i32> = start.unwrap_or("0,1,2,3,4,5,6").split(",")
        .filter_map(|s| s.parse().ok())
        .filter(|i| *i >= 0 && *i < 52)
        .collect();
    parsed.sort();
    if parsed.len() < 7 {
        Err(Json(ErrorResponse {errors: vec!["start must be an array of numbers between 0 and 52 seperated by ','"]}))
    } else {
        let mut initial: [i32;7] = [0, 0, 0, 0, 0, 0, 0];
        for i in 0..7 {
            initial[i] = parsed[i];
        }
        Ok(Json(CombinationsResponse::new(&combinations::combinations(&initial, max.unwrap_or(100)), max)))
    }
}

#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", routes![index, get_score, get_tests, get_combinations])
}