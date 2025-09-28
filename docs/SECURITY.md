# GAAIUS-VM Security Guide

## Security Principles
- Least privilege, defense in depth, zero-trust networking, continuous monitoring, and automated incident response.

## Key Controls
- Sandboxed execution (cgroups, namespaces, seccomp)
- KMS/HSM enforced signing
- Vault-based secrets
- mTLS between services
- PodSecurity, resource quotas, runtime scanning
- Policy enforcement (OPA)
- Key rotation

# ...existing code...
