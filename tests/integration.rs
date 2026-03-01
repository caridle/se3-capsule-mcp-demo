use se3_capsule_mcp_demo::controller::Controller;
use se3_capsule_mcp_demo::llm_stub::DeterministicLlm;

#[test]
fn demo_run_produces_trace() {
    let controller = Controller::new();
    let llm = DeterministicLlm;
    let report = controller.run("我想把上周买的那双运动鞋退了", &llm);
    assert_eq!(report.intent.action, "process_return");
    assert!(report.trace.len() >= 1);
    assert!(!report.final_reply.is_empty());
}
