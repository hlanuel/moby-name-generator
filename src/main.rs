use axum::{
    extract::Query,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::get,
    Json, Router,
};
use rand::{seq::SliceRandom, thread_rng};
use serde::{Deserialize, Serialize};
use serde_json::json;

const POSITIVE_ADJECTIVES: &[&str] = &[
    "admiring", "awesome", "brave", "bright", "calm", "clever", "confident", "cosmic",
    "dazzling", "determined", "eager", "elegant", "epic", "friendly", "funny", "gifted",
    "golden", "great", "happy", "hopeful", "jolly", "keen", "kind", "lively", "loving",
    "merry", "mighty", "noble", "optimistic", "proud", "radiant", "serene", "sunny",
    "sweet", "swift", "upbeat", "vibrant", "vivid", "warm", "witty", "wonderful", "zesty",
];

const NEGATIVE_ADJECTIVES: &[&str] = &[
    "angry", "bitter", "boring", "creepy", "cranky", "cruel", "dark", "dirty", "doleful",
    "dreary", "eerie", "evil", "fierce", "filthy", "foul", "frantic", "gloomy", "greedy",
    "grumpy", "harsh", "hostile", "jaded", "cursed", "manic", "mean", "miserable", "moody",
    "nasty", "naughty", "paranoid", "petty", "rude", "rusty", "savage", "scarred", "sour",
    "spooky", "stormy", "ugly", "vile", "weird", "wretched",
];

const NEUTRAL_ADJECTIVES: &[&str] = &[
    "amber", "arcane", "azure", "beta", "bold", "bronze", "crimson", "cyan", "delta",
    "elastic", "flat", "fuzzy", "giant", "glass", "gray", "hollow", "humble", "indigo",
    "ionic", "iron", "jagged", "latent", "lunar", "mellow", "neon", "nimble", "obscure",
    "olive", "pale", "plain", "placid", "poly", "prime", "proton", "quaint", "quiet",
    "rapid", "regal", "retro", "round", "solar", "stellar", "sudden", "tidal", "tiny",
    "umber", "vapor", "velvet", "violet", "zinc",
];

const NOUNS: &[&str] = &[
    "austin", "blackwell", "bohr", "brattain", "brown", "burnell", "cartwright", "curie",
    "darwin", "day", "dijkstra", "dolbear", "dirac", "einstein", "elion", "elysium",
    "fermat", "fermi", "feynman", "franklin", "galileo", "gauss", "goodall", "haibt",
    "hamilton", "hawking", "heisenberg", "hesketh", "hopper", "hoover", "jennings",
    "joliot", "johnson", "kalam", "kepler", "kitty", "knuth", "lamport", "lalande",
    "lehmann", "lovelace", "maxwell", "mccarthy", "mclaren", "mendel", "merkle",
    "mirzakhani", "moore", "newton", "nightingale", "noether", "ohm", "pascal", "pasteur",
    "perelman", "punnett", "ramanujan", "ride", "ritchie", "shamir", "shannon",
    "sutherland", "swartz", "tesla", "turing", "volhard", "wescoff", "wilbur", "wiles",
    "williams", "wilson", "wing", "wozniak", "yang", "ying", "zagallo",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Sentiment {
    Positive,
    Negative,
    Neutral,
}

impl Sentiment {
    fn adjectives(self) -> &'static [&'static str] {
        match self {
            Sentiment::Positive => POSITIVE_ADJECTIVES,
            Sentiment::Negative => NEGATIVE_ADJECTIVES,
            Sentiment::Neutral => NEUTRAL_ADJECTIVES,
        }
    }
}

fn generate_name(sentiment: Sentiment) -> (String, String, String) {
    let mut rng = thread_rng();
    let adjective = sentiment.adjectives().choose(&mut rng).unwrap();
    let noun = NOUNS.choose(&mut rng).unwrap();
    (format!("{}-{}", adjective, noun), adjective.to_string(), noun.to_string())
}

#[derive(Deserialize)]
struct GenerateParams {
    sentiment: Option<String>,
}

#[derive(Serialize)]
struct GenerateResponse {
    name: String,
    adjective: String,
    noun: String,
    sentiment: Sentiment,
}

async fn generate(Query(params): Query<GenerateParams>) -> Response {
    let sentiment = match params.sentiment.as_deref() {
        None | Some("") | Some("random") => {
            let all = [Sentiment::Positive, Sentiment::Negative, Sentiment::Neutral];
            *all.choose(&mut thread_rng()).unwrap()
        }
        Some("positive") => Sentiment::Positive,
        Some("negative") => Sentiment::Negative,
        Some("neutral") => Sentiment::Neutral,
        Some(other) => {
            return Json(json!({
                "error": format!("sentiment invalide: '{}' (attendu: positive, negative, neutral ou random)", other)
            }))
            .into_response();
        }
    };

    let (name, adjective, noun) = generate_name(sentiment);

    Json(GenerateResponse {
        name,
        adjective,
        noun,
        sentiment,
    })
    .into_response()
}

async fn index() -> Html<&'static str> {
    Html(include_str!("index.html"))
}

async fn not_found() -> Response {
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/plain"));
    (StatusCode::NOT_FOUND, headers, "404 not found").into_response()
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(index))
        .route("/api/generate", get(generate))
        .route("/healthz", get(|| async { "ok" }))
        .fallback(not_found);

    let addr = std::env::var("ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    println!("moby-name-generator listening on http://{}", addr);
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn each_sentiment_produces_its_kind_of_name() {
        for sentiment in [Sentiment::Positive, Sentiment::Negative, Sentiment::Neutral] {
            for _ in 0..50 {
                let (name, adjective, noun) = generate_name(sentiment);
                assert!(sentiment.adjectives().contains(&adjective.as_str()));
                assert!(NOUNS.contains(&noun.as_str()));
                assert_eq!(name, format!("{}-{}", adjective, noun));
            }
        }
    }

    #[test]
    fn lists_have_no_duplicates() {
        for list in [
            POSITIVE_ADJECTIVES,
            NEGATIVE_ADJECTIVES,
            NEUTRAL_ADJECTIVES,
            NOUNS,
        ] {
            let set: HashSet<&&str> = list.iter().collect();
            assert_eq!(set.len(), list.len());
        }
    }

    #[test]
    fn sentiment_categories_are_disjoint() {
        let pos: HashSet<&&str> = POSITIVE_ADJECTIVES.iter().collect();
        let neg: HashSet<&&str> = NEGATIVE_ADJECTIVES.iter().collect();
        let neu: HashSet<&&str> = NEUTRAL_ADJECTIVES.iter().collect();
        assert!(pos.is_disjoint(&neg));
        assert!(pos.is_disjoint(&neu));
        assert!(neg.is_disjoint(&neu));
    }
}
