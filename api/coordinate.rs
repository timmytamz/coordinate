use std::sync::Arc;
use std::task::{Context, Poll};

use coordinate::http::agents_after_each_visit::KeepGoingAfterTheAnswer;
use coordinate::launch::cloud::cloud_app;
use tower::{Service, ServiceBuilder};
use vercel_runtime::axum::VercelLayer;
use vercel_runtime::{AppState, Error, Request};

#[derive(Clone)]
struct LetAgentsFinishAfterTheAnswer<S>(S);

impl<S> Service<(AppState, Request)> for LetAgentsFinishAfterTheAnswer<S>
where
    S: Service<(AppState, Request)>,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = S::Future;

    fn poll_ready(&mut self, context: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.0.poll_ready(context)
    }

    fn call(&mut self, (state, mut request): (AppState, Request)) -> Self::Future {
        let keeper = state.clone();
        request
            .extensions_mut()
            .insert(KeepGoingAfterTheAnswer(Arc::new(move |job| {
                keeper.wait_until(job)
            })));
        self.0.call((state, request))
    }
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let router = cloud_app().await?;
    let app = ServiceBuilder::new()
        .layer(VercelLayer::new())
        .service(router);
    vercel_runtime::run(LetAgentsFinishAfterTheAnswer(app)).await
}
