use crate::llm_stub::Llm;
use crate::types::{CapsuleInput, CapsuleOutput};
use anyhow::{anyhow, Result};

pub trait Capsule {
    fn name(&self) -> &'static str;
    fn version(&self) -> &'static str;
    fn precheck(&self, input: &CapsuleInput) -> bool;
    fn execute(&self, input: &CapsuleInput, llm: &dyn Llm) -> Result<serde_json::Value>;
    fn postcheck(&self, output: &serde_json::Value) -> Result<Vec<String>>;

    fn run(&self, input: &CapsuleInput, llm: &dyn Llm) -> CapsuleOutput {
        if !self.precheck(input) {
            return CapsuleOutput {
                capsule: self.name().to_string(),
                ok: false,
                data: serde_json::json!({"error":"precheck_failed"}),
                violations: vec!["precheck_failed".to_string()],
            };
        }

        match self.execute(input, llm) {
            Ok(data) => match self.postcheck(&data) {
                Ok(violations) => CapsuleOutput {
                    capsule: self.name().to_string(),
                    ok: violations.is_empty(),
                    data,
                    violations,
                },
                Err(e) => CapsuleOutput {
                    capsule: self.name().to_string(),
                    ok: false,
                    data,
                    violations: vec![format!("postcheck_error: {}", e)],
                },
            },
            Err(e) => CapsuleOutput {
                capsule: self.name().to_string(),
                ok: false,
                data: serde_json::json!({"error": e.to_string()}),
                violations: vec![format!("execute_error: {}", e)],
            },
        }
    }
}

pub struct OrderQueryCapsule;

impl Capsule for OrderQueryCapsule {
    fn name(&self) -> &'static str {
        "order_query"
    }

    fn version(&self) -> &'static str {
        "0.1.0"
    }

    fn precheck(&self, input: &CapsuleInput) -> bool {
        input.intent.action == "process_return" && input.intent.slots.contains_key("item")
    }

    fn execute(&self, input: &CapsuleInput, llm: &dyn Llm) -> Result<serde_json::Value> {
        let item = input
            .intent
            .slots
            .get("item")
            .ok_or_else(|| anyhow!("missing slot: item"))?;
        let prompt = format!("Query order for item: {}", item);
        let raw = llm.complete(&prompt);
        Ok(serde_json::from_str::<serde_json::Value>(&raw)?)
    }

    fn postcheck(&self, output: &serde_json::Value) -> Result<Vec<String>> {
        let mut violations = Vec::new();
        if output.get("order_id").and_then(|v| v.as_str()).is_none() {
            violations.push("missing_order_id".to_string());
        }
        if output.get("status").and_then(|v| v.as_str()).is_none() {
            violations.push("missing_status".to_string());
        }
        Ok(violations)
    }
}

pub struct ReturnPolicyCapsule;

impl Capsule for ReturnPolicyCapsule {
    fn name(&self) -> &'static str {
        "return_policy"
    }

    fn version(&self) -> &'static str {
        "0.1.0"
    }

    fn precheck(&self, input: &CapsuleInput) -> bool {
        input.intent.action == "process_return" && input.state.contains_key("order_query")
    }

    fn execute(&self, input: &CapsuleInput, llm: &dyn Llm) -> Result<serde_json::Value> {
        let order = input
            .state
            .get("order_query")
            .ok_or_else(|| anyhow!("missing state: order_query"))?;
        let prompt = format!("Check policy for order: {}", order);
        let raw = llm.complete(&prompt);
        Ok(serde_json::from_str::<serde_json::Value>(&raw)?)
    }

    fn postcheck(&self, output: &serde_json::Value) -> Result<Vec<String>> {
        let mut violations = Vec::new();
        if output.get("eligible").and_then(|v| v.as_bool()).is_none() {
            violations.push("missing_eligible".to_string());
        }
        if output.get("reason").and_then(|v| v.as_str()).is_none() {
            violations.push("missing_reason".to_string());
        }
        Ok(violations)
    }
}
