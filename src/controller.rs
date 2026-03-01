use crate::capsules::{Capsule, OrderQueryCapsule, ReturnPolicyCapsule};
use crate::llm_stub::Llm;
use crate::types::{CapsuleInput, Intent, RunReport};
use serde_json::json;
use std::collections::HashMap;

pub struct Controller {
    capsules: HashMap<&'static str, Box<dyn Capsule>>,
}

impl Default for Controller {
    fn default() -> Self {
        Self::new()
    }
}

impl Controller {
    pub fn new() -> Self {
        let mut capsules: HashMap<&'static str, Box<dyn Capsule>> = HashMap::new();
        capsules.insert("order_query", Box::new(OrderQueryCapsule));
        capsules.insert("return_policy", Box::new(ReturnPolicyCapsule));
        Self { capsules }
    }

    pub fn parse_intent(&self, input: &str) -> Intent {
        let mut slots = HashMap::new();
        if input.contains("退") || input.contains("退货") {
            if input.contains("运动鞋") {
                slots.insert("item".to_string(), "运动鞋".to_string());
            }
            return Intent {
                action: "process_return".to_string(),
                slots,
                constraints: vec!["no_sensitive".to_string()],
            };
        }
        Intent {
            action: "unknown".to_string(),
            slots,
            constraints: vec![],
        }
    }

    pub fn plan(&self, intent: &Intent) -> Vec<&'static str> {
        match intent.action.as_str() {
            "process_return" => vec!["order_query", "return_policy"],
            _ => vec![],
        }
    }

    pub fn run(&self, raw_input: &str, llm: &dyn Llm) -> RunReport {
        let intent = self.parse_intent(raw_input);
        let mut state: HashMap<String, serde_json::Value> = HashMap::new();
        let mut trace = Vec::new();

        for cap_name in self.plan(&intent) {
            let capsule = match self.capsules.get(cap_name) {
                Some(c) => c,
                None => continue,
            };
            let input = CapsuleInput {
                intent: intent.clone(),
                state: state.clone(),
            };
            let out = capsule.run(&input, llm);
            state.insert(out.capsule.clone(), out.data.clone());
            trace.push(out);
        }

        let final_reply = match state.get("return_policy") {
            Some(v) => {
                let eligible = v.get("eligible").and_then(|x| x.as_bool()).unwrap_or(false);
                if eligible {
                    let label = v
                        .get("shipping_label")
                        .and_then(|x| x.as_str())
                        .unwrap_or("N/A");
                    format!("退货申请已提交，运单号：{}", label)
                } else {
                    "当前订单不符合退货条件".to_string()
                }
            }
            None => json!({"text":"unsupported"}).to_string(),
        };

        RunReport {
            input: raw_input.to_string(),
            intent,
            trace,
            final_reply,
        }
    }
}
