#!/bin/bash
# GAAIUS Provider Agent Prestart Script
# This script runs before the provider agent starts. Add custom logic as needed.
set -euo pipefail

echo "[PRESTART] Checking system requirements..."
# Check for required directories
mkdir -p /var/log/gaaius-provider-agent
mkdir -p /var/lib/gaaius-provider-agent
# Check for required config
if [ ! -f /etc/gaaius/provider-agent.yaml ]; then
  echo "[PRESTART] Missing config: /etc/gaaius/provider-agent.yaml" >&2
  exit 1
fi
# Check for KMS token
if [ -z "${GAIUS_KMS_TOKEN:-}" ]; then
  echo "[PRESTART] Missing KMS token" >&2
  exit 1
fi
# Check for agent secret
if [ -z "${GAIUS_AGENT_SECRET:-}" ]; then
  echo "[PRESTART] Missing agent secret" >&2
  exit 1
fi
# Custom prestart logic can be added here

echo "[PRESTART] All checks passed. Starting agent."
