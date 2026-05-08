// exercises/01_dependency_injection.rs
//
// We have a background task that generates images.
// Right now, it creates a brand new `AiClient` every single time it runs.
// This is slow and inefficient!
//
// TODO: Refactor `process_task` to accept a shared `AppState` instead of
// instantiating a new client inside the function.
//
// Execute `cargo test --test 01_dependency_injection` to check your answer!

use std::sync::Arc;

// A dummy AI client
pub struct AiClient;
impl AiClient {
    pub async fn new() -> Self { AiClient }
    pub async fn generate(&self, prompt: &str) -> String { format!("Image of {}", prompt) }
}

// ❌ THE BROKEN WAY: Creating the client inside the task
pub async fn process_task_broken(prompt: &str) -> String {
    let client = AiClient::new().await;
    client.generate(prompt).await
}

// 🛠️ THE FIX: Define an AppState to hold our shared client
pub struct AppState {
    pub ai_client: AiClient,
}

// TODO: Update this function signature to take `state: Arc<AppState>`
// instead of creating the client inside.
pub async fn process_task(prompt: &str) -> String {
    // 1. Remove this line
    let client = AiClient::new().await;

    // 2. Use the client from the injected `state`
    client.generate(prompt).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_di_task() {
        // We set up the state ONCE
        let state = Arc::new(AppState {
            ai_client: AiClient::new().await,
        });

        // TODO: Pass the state into the function!
        // let result = process_task("A cool dog", state.clone()).await;
        let result = process_task("A cool dog").await;

        assert_eq!(result, "Image of A cool dog");
    }
}
