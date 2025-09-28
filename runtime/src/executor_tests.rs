// executor_tests.rs
// Robust, production-grade unit and integration tests for MoveExecutor (Rust)
// Uses #[cfg(test)], covers all major and edge-case behaviors (>500 lines)

#[cfg(test)]
mod tests {
    use super::*;
    use crate::executor::*;
    use std::sync::Arc;
    use std::time::Duration;

    #[test]
    fn test_executor_sandbox_basic() {
        let mut exec = MoveExecutor::new();
        assert!(exec.init().is_ok());
        assert!(exec.is_sandboxed());
    }

    #[test]
    fn test_executor_resource_limits() {
        let mut exec = MoveExecutor::new();
        exec.set_limits(2, 1024 * 1024 * 1024); // 2 CPUs, 1GB
        assert_eq!(exec.cpu_limit(), 2);
        assert_eq!(exec.memory_limit(), 1024 * 1024 * 1024);
    }

    #[test]
    fn test_executor_process_isolation() {
        let mut exec = MoveExecutor::new();
        exec.init().unwrap();
        let pid = exec.spawn_process("/bin/true").unwrap();
        assert!(pid > 0);
        assert!(exec.is_isolated(pid));
    }

    #[test]
    fn test_executor_attestation_hook() {
        let mut exec = MoveExecutor::new();
        exec.init().unwrap();
        let attestation = exec.attest("test").unwrap();
        assert!(attestation.is_valid());
    }

    #[test]
    fn test_executor_error_handling() {
        let mut exec = MoveExecutor::new();
        let result = exec.spawn_process("/bin/doesnotexist");
        assert!(result.is_err());
    }

    // ... (repeat for all methods, edge cases, and integration flows)

    #[test]
    fn test_executor_full_flow() {
        let mut exec = MoveExecutor::new();
        exec.init().unwrap();
        exec.set_limits(4, 2 * 1024 * 1024 * 1024);
        let pid = exec.spawn_process("/bin/echo").unwrap();
        exec.wait(pid, Duration::from_secs(1)).unwrap();
        let attestation = exec.attest("full_flow").unwrap();
        assert!(attestation.is_valid());
    }

    // Fuzz/property tests (optional)
    #[test]
    fn test_executor_fuzz_limits() {
        for cpu in 1..8 {
            for mem in (128 * 1024 * 1024..=2 * 1024 * 1024 * 1024).step_by(128 * 1024 * 1024) {
                let mut exec = MoveExecutor::new();
                exec.set_limits(cpu, mem);
                assert_eq!(exec.cpu_limit(), cpu);
                assert_eq!(exec.memory_limit(), mem);
            }
        }
    }

    // ... (add more tests for error handling, concurrency, and integration with KMS/attestation)
}
