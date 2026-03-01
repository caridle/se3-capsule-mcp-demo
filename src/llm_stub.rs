pub trait Llm {
    fn complete(&self, prompt: &str) -> String;
}

pub struct DeterministicLlm;

impl Llm for DeterministicLlm {
    fn complete(&self, prompt: &str) -> String {
        let p = prompt.to_lowercase();
        if p.contains("query order") {
            return r#"{"order_id":"2025-1120","status":"delivered","days_since_delivery":9}"#
                .to_string();
        }
        if p.contains("check policy") {
            return r#"{"eligible":true,"reason":"vip exception","shipping_label":"SF123456"}"#
                .to_string();
        }
        r#"{"text":"ok"}"#.to_string()
    }
}
