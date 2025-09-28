#!/bin/bash
# GAAIUS Provider Agent Poststop Script
# This script runs after the provider agent stops. Add custom logic as needed.
set -euo pipefail

echo "[POSTSTOP] Agent stopped at $(date)"
# Example: Deregister from central controller
# curl -X POST https://controller.gaaius.io/deregister -d "agent_id=$GAIUS_AGENT_ID"
# Custom poststop logic can be added here
