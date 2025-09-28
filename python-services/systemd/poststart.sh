#!/bin/bash
# GAAIUS Provider Agent Poststart Script
# This script runs after the provider agent starts. Add custom logic as needed.
set -euo pipefail

echo "[POSTSTART] Agent started at $(date)"
# Example: Register with central controller
# curl -X POST https://controller.gaaius.io/register -d "agent_id=$GAIUS_AGENT_ID"
# Custom poststart logic can be added here
