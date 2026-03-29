# Rohe

> _"Less is more."_ — Mies van der Rohe

An architecture-driven AI coding assistant. Named after the architect who believed structure and clarity were inseparable.

## The Idea

Most AI coding tools work bottom-up — you have files, the AI helps you write them. Rohe inverts this. You define the architecture, Rohe implements it within strict boundaries.

The engineer stays the senior architect. Rohe is the junior that implements exactly what it's told — no more, no less.

## How It Works

Rohe runs as a background server you interact with via CLI.

```bash
# start the server
rohe server start

# register a project
rohe project init ./my-project rust

# create an agent for a specific file
rohe agent new src/graph.rs "Implement a dependency graph with Vec<Node> and a HashMap index"

# continue the conversation
rohe agent send <AGENT_ID> "Add incremental reparsing using the old tree"
```

Each agent is a focused conversation about a single file. It loads the file's content, its dependencies from the project graph, and a system prompt describing the project context. It then enters a loop with the LLM until the task is done.

## Architecture

```
rohe server          — long-running daemon
  ServerState
    Projects
      Graph           — dependency graph built with tree-sitter
        Nodes         — one per file, with AST and edges
      Agents
        Agent         — one per file task, with full conversation history
```

The graph is built once on project init and updated incrementally on file changes. Agents use the graph to understand what a file depends on, loading dependencies as context automatically.

## Plugin System

Language support is provided through plugins. Rohe ships with a native Rust plugin and is designed to support community plugins distributed as `.wasm` files — no recompilation needed.

```toml
# rohe.toml
[plugin]
name = "rust"
# or bring your own:
# path = "~/.rohe/plugins/my-language.wasm"
```

A plugin implements three things:

- Which files to include (`file_regex`)
- How to parse them (`language` — a tree-sitter grammar)
- How to extract imports and resolve them to other files (`extract_edges`)

## Agent Loop

Each agent maintains a conversation with the LLM. The LLM always responds in one of three structured formats:

```json
{ "type": "Done", "data": { "result": "..." } }
{ "type": "Question", "data": { "text": "..." } }
{ "type": "ToolCall", "data": { "name": "...", "input": {} } }
```

- **Done** — the agent writes the result and marks itself complete
- **Question** — the agent pauses and waits for your input via `rohe agent send`
- **ToolCall** — the agent calls a tool (read file, search codebase) and continues

## Status

Early development. Rust plugin works. Agent loop works. LLM integration (Anthropic) in progress.

**Not ready for production use.**

## Roadmap

### Core Functionality
- [ ] Configuration system (global `~/.rohe/config.toml` + project-local `rohe.toml`)
- [ ] LLM integration (Anthropic API + AWS Bedrock)
- [ ] Agent tool calling system
  - [ ] Graph query tools (find dependencies, explore codebase)
  - [ ] Test execution in Docker environments
  - [ ] File read/write operations
- [ ] Test-first workflow: agents propose tests before implementation
- [ ] Permission system: agents request access to dependencies/packages
- [ ] Comprehensive tests for graph building and incremental updates

### Future Vision
- [ ] VS Code extension with interactive graph visualization
  - [ ] UML-style dependency graph view
  - [ ] Visual agent creation and monitoring
  - [ ] Real-time agent status (processing/blocked/done)
  - [ ] Inline test approval workflow
- [ ] Enhanced agent context awareness
  - [ ] Package dependency suggestions from graph patterns
  - [ ] Smart import recommendations based on similar files
- [ ] WASM plugin system for community-contributed language support

## Philosophy

- The spec is the truth. Agents implement exactly what is described.
- The graph enforces scope. An agent knows its dependencies — nothing more.
- Plugins keep the core lean. Language support is opt-in and community-driven.
- The tool is invisible. Drop it into any project, remove it without a trace.

## License

MIT
