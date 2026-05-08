// exercises/02_tower_middleware.rs
//
// Our task occasionally hangs forever! We need to apply a 1-second timeout.
// Instead of writing `tokio::time::timeout` inside the task, let's use a
// `tower` Service so we can snap it onto ANY task.
//
// TODO: Wrap the `MyTask` service in a `tower::timeout::Timeout` layer.
//
// Execute `cargo test --test 02_tower_middleware` to check your answer!

use std::time::Duration;
use tower::{Service, ServiceBuilder, ServiceExt};

// A dummy task service that takes a long time
#[derive(Clone)]
pub struct SlowTask;

impl Service<&'static str> for SlowTask {
    type Response = String;
    type Error = std::convert::Infallible;
    type Future = std::pin::Pin<Box<dyn std::future::Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, _cx: &mut std::task::Context<'_>) -> std::task::Poll<Result<(), Self::Error>> {
        std::task::Poll::Ready(Ok(()))
    }

    fn call(&mut self, req: &'static str) -> Self::Future {
        Box::pin(async move {
            // Simulates a task taking 5 seconds
            tokio::time::sleep(Duration::from_secs(5)).await;
            Ok(format!("Finished: {}", req))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_tower_timeout() {
        let slow_task = SlowTask;

        // TODO: Use `ServiceBuilder` to add a `.timeout(Duration::from_secs(1))`
        // to our `slow_task`.
        let mut service_with_timeout = slow_task; // Change this line!

        // If the timeout works, this should return an Error (timeout elapsed)
        let result = service_with_timeout.ready().await.unwrap().call("Process this").await;

        assert!(result.is_err(), "The task should have timed out!");
    }
}
