// exercises/03_result_tracking.rs
//
// Our queue system currently uses fire-and-forget. We don't know who requested
// the task, and we don't save the result anywhere.
//
// TODO: Update the payload structure to include a `task_id` and `user_id`.
// Then, simulate writing the result to a database.

use serde::{Deserialize, Serialize};
use serde_json::Value;

// ❌ THE OLD WAY
#[derive(Debug, Deserialize)]
pub struct OldPayload {
    pub data: Value,
}

// 🛠️ THE FIX: Add Metadata
#[derive(Debug, Deserialize)]
pub struct TaskEnvelope {
    pub task_id: String,
    pub user_id: String,
    pub payload: Value,
}

// A dummy database function
pub async fn save_result(task_id: &str, user_id: &str, success: bool) {
    println!("Saved result for Task {} by User {}: {}", task_id, user_id, success);
}

// TODO: Modify this function to take `TaskEnvelope` instead of `OldPayload`.
// Inside, call `save_result` with the new metadata before returning.
pub async fn execute_task(req: OldPayload) -> bool {
    println!("Executing with data: {:?}", req.data);

    // Simulate task success
    let success = true;

    // TODO: Call `save_result(req.task_id, req.user_id, success).await` here.

    success
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[tokio::test]
    async fn test_result_tracking() {
        // TODO: Build a TaskEnvelope here instead of OldPayload
        let req = OldPayload {
            data: json!({"action": "resize_image"}),
        };

        let result = execute_task(req).await;
        assert!(result);
    }
}
