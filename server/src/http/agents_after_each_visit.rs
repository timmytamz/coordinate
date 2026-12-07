use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;

use crate::coordinate::{AgentTiming, Coordinate};

pub type BackgroundJob = Pin<Box<dyn Future<Output = ()> + Send>>;

#[derive(Clone)]
pub struct KeepGoingAfterTheAnswer(pub Arc<dyn Fn(BackgroundJob) + Send + Sync>);

pub async fn run_agents_after_each_visit(
    State(coordinate): State<Coordinate>,
    request: Request,
    next: Next,
) -> Response {
    let keep_going = request
        .extensions()
        .get::<KeepGoingAfterTheAnswer>()
        .cloned();
    if coordinate.agent_timing == AgentTiming::BeforeTheAnswer {
        let response = next.run(request).await;
        if coordinate.agents_are_waiting() {
            coordinate.run_waiting_agents().await;
        }
        return response;
    }
    let response = next.run(request).await;
    if coordinate.agents_are_waiting() {
        let job: BackgroundJob = Box::pin(async move { coordinate.run_waiting_agents().await });
        match keep_going {
            Some(KeepGoingAfterTheAnswer(start)) => start(job),
            None => {
                tokio::spawn(job);
            }
        }
    }
    response
}
