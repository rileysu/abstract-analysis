# Development

The repo holds no source code, build or tests yet. Add each command, standard and check here as the change that brings it lands.

## Setup

- Claude Code loads the rflow plugin from `.claude/settings.json` once you trust the repo. That file registers the `rileysu/rflow` marketplace and turns off Claude Code's bundled skills.
- OpenCode loads rflow and this guide from `opencode.json`.
- `models.json` names the model each rflow agent tier runs on, per harness. Edit it to change an agent's model.
