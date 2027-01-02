//! Seam 7, live: the real provider. Off by default so the suite stays offline (CA-10);
//! opt in with the credential in the environment:
//!
//! ```text
//! RIPWIRE_BROKER_JEV_API_KEY=... cargo test --features online --test online_live -- --ignored
//! ```
//!
//! The same tests run against Cloudflare's Clef (D-166), with the Workers AI token in
//! `RIPWIRE_BROKER_CLEF_API_KEY`. These names are read by the tests only; the binary has no
//! such variables:
//!
//! ```text
//! RIPWIRE_BROKER_LIVE_PROVIDER=cloudflare RIPWIRE_BROKER_LIVE_ACCOUNT_ID=... \
//!   RIPWIRE_BROKER_CLEF_API_KEY=... \
//!   cargo test --features online --test online_live -- --ignored
//! ```
//!
//! The call names the provider's pinned model and no other: `jev-1.16.0` on TypeSafe,
//! `clef-2` on Cloudflare. `RIPWIRE_BROKER_LIVE_MODEL`, if set, must be that same name.
//!
//! Only invented content is sent (the S4.0b corpus and `common::sample_repo`), and only
//! digests, probabilities and timings are printed (PRD §23.14).
#![cfg(feature = "online")]

mod common;
#[path = "common/jev_corpus.rs"]
mod jev_corpus;

use ripwire_broker::broker::{Broker, BrokerConfig, TaskRequest};
use ripwire_broker::online::classifier::Classifier;
use ripwire_broker::online::credential::Credential;
use ripwire_broker::online::jev::JevClient;
use ripwire_broker::online::{JevProvider, OnlineConfig};
use ripwire_broker::upstream::{RipwireUpstream, UpstreamConfig};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// These tests only run when asked for with `--ignored`; asked for without a key, they fail
/// instead of passing without checking anything.
fn live_client() -> JevClient {
    live_client_for(live_target().0)
}

/// A client for one provider's pinned model. TypeSafe takes no account; Cloudflare needs one.
fn live_client_for(provider: JevProvider) -> JevClient {
    let var = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
    let key = match provider {
        JevProvider::TypeSafe => Credential::from_env()
            .expect("the live tests need RIPWIRE_BROKER_JEV_API_KEY in the environment"),
        JevProvider::Cloudflare => Credential::from_env_value(
            var("RIPWIRE_BROKER_CLEF_API_KEY").as_deref(),
        )
        .expect("the Cloudflare live tests need RIPWIRE_BROKER_CLEF_API_KEY in the environment"),
    };
    let account = match provider {
        JevProvider::TypeSafe => None,
        JevProvider::Cloudflare => {
            var("RIPWIRE_BROKER_LIVE_ACCOUNT_ID").or_else(|| var("RIPWIRE_BROKER_ACCOUNT_ID"))
        }
    };
    let timeout = Duration::from_secs(15);
    JevClient::for_provider(
        provider,
        account.as_deref(),
        Some(key),
        provider.default_model(),
        timeout,
    )
    .unwrap()
}

/// Who the live tests ask: TypeSafe's pinned model unless `RIPWIRE_BROKER_LIVE_PROVIDER` says
/// otherwise. The model is always that provider's pin, never an older name.
fn live_target() -> (JevProvider, Option<String>, String) {
    let var = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
    let provider = match var("RIPWIRE_BROKER_LIVE_PROVIDER") {
        None => JevProvider::TypeSafe,
        Some(name) => JevProvider::parse(&name).expect("typesafe or cloudflare"),
    };
    let model = provider.default_model().to_string();
    if let Some(asked) = var("RIPWIRE_BROKER_LIVE_MODEL") {
        assert_eq!(
            asked,
            model,
            "live tests call only {model} on {}",
            provider.name()
        );
    }
    let account =
        var("RIPWIRE_BROKER_LIVE_ACCOUNT_ID").or_else(|| var("RIPWIRE_BROKER_ACCOUNT_ID"));
    (provider, account, model)
}

#[test]
fn the_live_tests_call_only_the_pinned_model() {
    let (provider, _, model) = live_target();
    assert_eq!(model, provider.default_model());
    match provider {
        JevProvider::TypeSafe => assert_eq!(model, "jev-1.16.0"),
        JevProvider::Cloudflare => assert_eq!(model, "clef-2"),
    }
}

#[tokio::test]
#[ignore = "calls the real provider; set RIPWIRE_BROKER_JEV_API_KEY or RIPWIRE_BROKER_CLEF_API_KEY"]
async fn a_real_provider_classifies_the_synthetic_corpus() {
    let client = live_client();
    let [mut admission, mut selection] = <[_; 2]>::try_from(jev_corpus::requests()).unwrap();
    let model = live_target().2;
    for req in [&mut admission, &mut selection] {
        req.model = model.clone();
        assert_eq!(req.model, model);
    }

    for req in [&admission, &selection] {
        let started = Instant::now();
        let answers = client.classify(req).await.unwrap();
        let digest = Sha256::digest(serde_json::to_string(req).unwrap())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        eprintln!(
            "{model} sha256:{digest} {:?} in {} ms",
            answers,
            started.elapsed().as_millis()
        );
        assert_eq!(answers.len(), req.questions.0.len());
        assert!(
            answers
                .iter()
                .all(|p| p.is_some_and(|p| (0.0..=1.0).contains(&p)))
        );
    }
    let a = client.classify(&admission).await.unwrap();
    assert!(a[0].unwrap() > 0.25, "auth.py is admitted");
    assert!(a[1].unwrap() > 0.25, "its test is admitted");
    assert!(a[2].unwrap() <= 0.25, "an unrelated CSV writer is not");
    let s = client.classify(&selection).await.unwrap();
    assert!(s[0].unwrap() > 0.5, "validate_token is evidence");
    assert!(client.response_bytes().total > 0);
}

#[tokio::test]
#[ignore = "calls the real provider and ripwire; set RIPWIRE_BROKER_JEV_API_KEY or RIPWIRE_BROKER_CLEF_API_KEY"]
async fn a_real_provider_enriches_a_synthetic_repository() {
    assert!(
        common::ripwire_available(),
        "the live tests need ripwire on PATH"
    );
    let client = live_client();
    let repo = common::sample_repo();
    let upstream = RipwireUpstream::spawn(UpstreamConfig::new(repo.path()))
        .await
        .unwrap();
    let mut config = BrokerConfig::new(repo.path());
    config.online = Some(OnlineConfig::new(Arc::new(client)).with_provider(live_target().0));
    let broker = Broker::connect(Arc::new(upstream), config).await.unwrap();

    let started = Instant::now();
    let env = broker
        .context_for_task(TaskRequest::new("how are login tokens validated?"))
        .await
        .unwrap();

    let online = env.provenance.online.clone().unwrap();
    eprintln!(
        "{} discovery {} with {} requests in {} ms",
        online.model,
        online.discovery,
        online.requests,
        started.elapsed().as_millis()
    );
    assert_eq!(online.model, live_target().2);
    assert_eq!(online.discovery, "complete");
    assert!(online.requests > 0);
    assert!(
        env.items.iter().any(|i| i.semantic.is_some()),
        "some item carries semantic evidence"
    );
    assert!(env.budget.estimated_tokens <= env.budget.requested_tokens);
}

/// jev-mem T2.0 (V14): the pinned model answers a Choice in the shape PRD jev-mem §7 expects.
/// Until this has run once and its result is in the changelog, implicit time (T2.7) and the
/// representation decision (Phase 4) rest on the documented contract only.
#[tokio::test]
#[ignore = "calls the real provider; set RIPWIRE_BROKER_JEV_API_KEY or RIPWIRE_BROKER_CLEF_API_KEY"]
async fn the_pinned_model_answers_a_choice() {
    let started = Instant::now();
    let (selected, probabilities) = choice_as(&live_client()).await;
    eprintln!(
        "{} choice: {selected}, probabilities {probabilities:?}, {} ms",
        live_target().2,
        started.elapsed().as_millis()
    );
    assert_eq!(selected, "after", "invented content with an explicit order");
}

/// Same synthetic corpus and the same Choice, `jev-1.16.0` against `clef-2`. The probabilities
/// may differ; the decisions the broker would take from them may not.
#[tokio::test]
#[ignore = "calls Jev and Clef; set RIPWIRE_BROKER_JEV_API_KEY and RIPWIRE_BROKER_CLEF_API_KEY"]
async fn jev_and_clef_agree_on_the_synthetic_answers() {
    use ripwire_broker::online::decision::{admit, select};

    let jev = live_client_for(JevProvider::TypeSafe);
    let clef = live_client_for(JevProvider::Cloudflare);
    assert_eq!(jev.model(), "jev-1.16.0");
    assert_eq!(clef.model(), "clef-2");

    let [mut admission, mut selection] = <[_; 2]>::try_from(jev_corpus::requests()).unwrap();
    let jev_admission = classify_as(&jev, &mut admission).await;
    let clef_admission = classify_as(&clef, &mut admission).await;
    compare_answers("admission", &jev_admission, &clef_admission);
    for (i, (left, right)) in jev_admission.iter().zip(&clef_admission).enumerate() {
        assert_eq!(
            admit(*left),
            admit(*right),
            "admission q{i}: jev {left:?} clef {right:?}"
        );
    }

    let jev_selection = classify_as(&jev, &mut selection).await;
    let clef_selection = classify_as(&clef, &mut selection).await;
    compare_answers("selection", &jev_selection, &clef_selection);
    for (i, (left, right)) in jev_selection.iter().zip(&clef_selection).enumerate() {
        assert_eq!(
            select(*left),
            select(*right),
            "selection q{i}: jev {left:?} clef {right:?}"
        );
    }

    let (jev_choice, jev_probs) = choice_as(&jev).await;
    let (clef_choice, clef_probs) = choice_as(&clef).await;
    eprintln!(
        "choice: jev-1.16.0 {jev_choice:?} {jev_probs:?} clef-2 {clef_choice:?} {clef_probs:?}"
    );
    assert_eq!(jev_choice, clef_choice, "the two models chose differently");
    assert_eq!(jev_choice, "after");
}

async fn classify_as(
    client: &JevClient,
    req: &mut ripwire_broker::online::request::JevRequest,
) -> Vec<Option<f64>> {
    req.model = client.model().to_string();
    let answers = client.classify(req).await.expect("a valid classification");
    assert_eq!(answers.len(), req.questions.0.len());
    answers
}

fn compare_answers(stage: &str, jev: &[Option<f64>], clef: &[Option<f64>]) {
    assert_eq!(jev.len(), clef.len());
    for (i, (left, right)) in jev.iter().zip(clef).enumerate() {
        let delta = match (left, right) {
            (Some(a), Some(b)) => (a - b).abs(),
            _ => f64::NAN,
        };
        eprintln!("{stage} q{i}: jev-1.16.0 {left:?} clef-2 {right:?} delta {delta:.4}");
        assert!(
            left.is_some() && right.is_some(),
            "{stage} q{i} is unknown: jev {left:?} clef {right:?}"
        );
    }
}

async fn choice_as(client: &JevClient) -> (String, std::collections::BTreeMap<String, f64>) {
    use ripwire_broker::online::classifier::MemoryClassifier;
    use ripwire_broker::online::request::{JevQuestion, StateRequest};
    use ripwire_broker::online::response::Decision;

    let req = StateRequest::new(
        client.model(),
        serde_json::json!({
            "new_memory": {"id": "m2", "content": "Mira bought a new bicycle on 16 May."},
            "candidates": [{"id": "m1", "content": "Mira's old bicycle broke on 14 May."}]
        }),
        vec![JevQuestion::choice(
            "Which temporal relation holds from new_memory.content to candidates[0].content? \
             Judge only from the supplied accounts.",
            &[
                ("before", "new_memory happened before candidates[0]."),
                ("after", "new_memory happened after candidates[0]."),
                ("unknown", "The accounts do not support any relation."),
            ],
        )],
    );
    let got = client.decide(&req).await.expect("a valid response");
    let Decision::Choice {
        selected,
        probabilities,
        ..
    } = &got[0]
    else {
        panic!("not a valid Choice: {:?}", got[0]);
    };
    (selected.clone(), probabilities.clone())
}
