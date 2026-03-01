# SE 3.0 Capsule + MCP Demo (可公开版本)

目标：提供一个不依赖真实数据与外部模型服务的最小可运行演示，用于展示“意图→胶囊→编排→契约检查→结果报告”的关键链路，可作为预研佐证材料归档或公开发布。

## 运行

前置：安装 Rust（stable）。

```bash
cargo run -- --input "我想把上周买的那双运动鞋退了"
```

输出：控制台打印结构化 JSON 报告（包含意图解析结果、胶囊执行轨迹、契约检查结果与最终回复）。

## 结构

- `src/llm_stub.rs`：确定性 LLM Stub（离线可运行）
- `src/capsules.rs`：能力胶囊接口与两个示例胶囊
- `src/registry.rs`：胶囊注册表与元数据加载（`capsule_manifest.json`）
- `src/controller.rs`：控制器（MCP 编排）
- `evidence/sample_run.txt`：示例运行记录（可直接作为材料归档）

## 复现检查

```bash
cargo test
```

