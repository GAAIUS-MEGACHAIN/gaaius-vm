//! Governance: Policy, compliance, and monetization for GAAIUS VM

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct Policy {
    pub id: String,
    pub description: String,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub struct MonetizationRule {
    pub id: String,
    pub description: String,
    pub fee_basis_points: u32,
    pub enabled: bool,
}

#[derive(Debug)]
pub struct Governance {
    policies: Arc<Mutex<HashMap<String, Policy>>>,
    monetization: Arc<Mutex<HashMap<String, MonetizationRule>>>,
}

impl Governance {
    pub fn new() -> Self {
        Self {
            policies: Arc::new(Mutex::new(HashMap::new())),
            monetization: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn add_policy(&self, id: &str, description: &str) {
        let policy = Policy {
            id: id.to_string(),
            description: description.to_string(),
            enabled: true,
        };
        self.policies.lock().unwrap().insert(id.to_string(), policy);
    }

    pub fn enforce_policy(&self, id: &str) -> bool {
        self.policies.lock().unwrap().get(id).map(|p| p.enabled).unwrap_or(false)
    }

    pub fn add_monetization_rule(&self, id: &str, description: &str, fee_basis_points: u32) {
        let rule = MonetizationRule {
            id: id.to_string(),
            description: description.to_string(),
            fee_basis_points,
            enabled: true,
        };
        self.monetization.lock().unwrap().insert(id.to_string(), rule);
    }

    pub fn get_fee(&self, id: &str, amount: u64) -> Option<u64> {
        self.monetization.lock().unwrap().get(id).and_then(|r| {
            if r.enabled {
                Some(amount * r.fee_basis_points as u64 / 10_000)
            } else {
                None
            }
        })
    }

    pub fn list_policies(&self) -> Vec<Policy> {
        self.policies.lock().unwrap().values().cloned().collect()
    }

    pub fn list_monetization_rules(&self) -> Vec<MonetizationRule> {
        self.monetization.lock().unwrap().values().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_policy_and_monetization() {
        let governance = Governance::new();
        governance.add_policy("p1", "Only allow audited contracts");
        assert!(governance.enforce_policy("p1"));
        governance.add_monetization_rule("tx_fee", "Transaction fee", 50);
        assert_eq!(governance.get_fee("tx_fee", 10_000), Some(50));
    }
}
