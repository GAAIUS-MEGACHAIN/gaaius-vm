# GAAIUS-VM Deployment Guide

## Prerequisites
- Rust toolchain, Node.js, Docker, Python 3.11, kubectl, Helm, Postgres, IPFS

## Steps
1. Build runtime: `cd runtime && cargo build --release && cargo test`
2. Build Python services: `cd python-services && python -m venv venv && . venv/bin/activate && pip install -r requirements.txt && pytest`
3. Compile & deploy contracts: `cd contracts && npm install && npx hardhat test && npx hardhat run --network localhost scripts/deploy.js`
4. Run local docker-compose: `docker-compose up --build`
5. Kubernetes/Helm: `helm install gaaius-vm helm/gaaius-vm-chart -f helm/gaaius-values.yaml`

# ...existing code...
