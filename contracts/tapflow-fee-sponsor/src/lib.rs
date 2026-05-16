#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Symbol};

const ADMIN: Symbol = symbol_short!("ADMIN");

#[contract]
pub struct TapflowFeeSponsor;

#[contractimpl]
impl TapflowFeeSponsor {
    /// One-time setup. Production deployments should harden admin rotation and pause hooks.
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&ADMIN) {
            panic!("already initialized");
        }
        env.storage().instance().set(&ADMIN, &admin);
    }

    /// Returns the configured admin address.
    pub fn admin(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&ADMIN)
            .expect("not initialized")
    }

    /// Boilerplate authorization hook — extend with vault balances and policy checks.
    pub fn authorize_sponsor(_env: Env, _integrator: Address, max_fee: i128) -> i128 {
        max_fee
    }

    /// On-chain version for backend compatibility checks.
    pub fn version() -> &'static str {
        "0.1.0"
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    #[test]
    fn initializes_and_reads_admin() {
        let env = Env::default();
        let contract_id = env.register(TapflowFeeSponsor, ());
        let client = TapflowFeeSponsorClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        client.initialize(&admin);
        assert_eq!(client.admin(), admin);
    }
}
