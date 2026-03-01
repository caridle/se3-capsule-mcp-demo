use se3_capsule_mcp_demo::controller::Controller;
use se3_capsule_mcp_demo::llm_stub::DeterministicLlm;
use se3_capsule_mcp_demo::registry::CapsuleRegistry;
use std::env;

fn parse_arg_value(args: &[String], key: &str) -> Option<String> {
    args.iter()
        .position(|x| x == key)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    let input = parse_arg_value(&args, "--input")
        .or_else(|| parse_arg_value(&args, "-i"))
        .unwrap_or_else(|| "我想把上周买的那双运动鞋退了".to_string());

    let registry = CapsuleRegistry::load_from_file("capsule_manifest.json")?;
    let controller = Controller::new();
    let llm = DeterministicLlm;

    println!("capsules:");
    for m in registry.list() {
        println!("- {}@{} {}", m.name, m.version, m.description);
    }

    let report = controller.run(&input, &llm);
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
