use soroban_sdk::{contractimpl, Address, Env, String, Vec};

use crate::storage;
use crate::types::{Provider, ServiceItem};
use crate::Registry;

#[contractimpl]
impl Registry {
    pub fn get_admin(env: Env) -> Address {
        storage::get_admin(&env)
    }

    pub fn get_pending_admin(env: Env) -> Option<Address> {
        storage::get_pending_admin(&env)
    }

    pub fn version(_env: Env) -> String {
        String::from_str(&_env, env!("CARGO_PKG_VERSION"))
    }

    pub fn get_provider(env: Env, provider_addr: Address) -> Provider {
        storage::get_provider(&env, &provider_addr)
    }

    pub fn list_providers(env: Env, start: u32, limit: u32) -> Vec<Provider> {
        storage::list_providers(&env, start, limit)
    }

    pub fn provider_counts(env: Env) -> (u32, u32, u32) {
        storage::provider_counts(&env)
    }

    pub fn providers_in(env: Env, country: String, start: u32, limit: u32) -> Vec<Provider> {
        storage::providers_in(&env, country, start, limit)
    }

    pub fn is_active_provider(env: Env, provider_addr: Address) -> bool {
        storage::is_active_provider(&env, &provider_addr)
    }

    pub fn get_service(env: Env, provider_addr: Address, code: u32) -> ServiceItem {
        storage::get_service(&env, &provider_addr, code)
    }

    pub fn get_services(env: Env, provider_addr: Address, codes: Vec<u32>) -> Vec<ServiceItem> {
        storage::get_services(&env, &provider_addr, &codes)
    }

    pub fn get_service_price(env: Env, provider_addr: Address, code: u32) -> i128 {
        storage::get_service_price(&env, &provider_addr, code)
    }

    pub fn get_upcoming_price(env: Env, provider_addr: Address, code: u32) -> (i128, u64) {
        storage::get_upcoming_price(&env, &provider_addr, code)
    }

    pub fn is_service_available(env: Env, provider_addr: Address, code: u32) -> bool {
        storage::is_service_available(&env, &provider_addr, code)
    }

    pub fn is_attester(env: Env, addr: Address) -> bool {
        storage::is_attester(&env, &addr)
    }

    pub fn list_attesters(env: Env, start: u32, limit: u32) -> Vec<Address> {
        storage::list_attesters(&env, start, limit)
    }

    pub fn get_capacity(env: Env, provider_addr: Address) -> u32 {
        storage::get_capacity(&env, &provider_addr)
    }

    pub fn is_verifier(env: Env, addr: Address) -> bool {
        storage::is_verifier(&env, &addr)
    }
}
