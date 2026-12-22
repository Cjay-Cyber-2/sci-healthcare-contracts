use sci_common;
use soroban_sdk::{contractimpl, Address, BytesN, Env, String};

use crate::events;
use crate::storage;
use crate::types::ProviderStatus;
use crate::Registry;

#[contractimpl]
impl Registry {
    pub fn initialize(env: Env, admin: Address) {
        storage::initialize(&env, &admin);
        events::Initialized { admin }.publish(&env);
    }

    pub fn propose_admin(env: Env, admin: Address, new_admin: Address) {
        admin.require_auth();
        storage::require_admin(&env, &admin);
        storage::propose_admin(&env, &new_admin);
        events::AdminProposed { admin, pending_admin: new_admin }.publish(&env);
    }

    pub fn accept_admin(env: Env, new_admin: Address) {
        new_admin.require_auth();
        storage::take_pending_admin(&env, &new_admin);
        events::AdminChanged { new_admin }.publish(&env);
    }

    pub fn register_provider(
        env: Env,
        owner: Address,
        name: String,
        country: String,
        category: crate::types::ProviderCategory,
    ) {
        owner.require_auth();
        storage::register_provider(&env, &owner, name.clone(), country.clone(), category.clone());
        events::ProviderRegistered {
            provider: owner,
            name,
            country,
            registered_at: env.ledger().timestamp(),
            category,
        }
        .publish(&env);
    }

    pub fn update_provider(
        env: Env,
        owner: Address,
        name: String,
        country: String,
    ) {
        owner.require_auth();
        storage::update_provider(&env, &owner, name.clone(), country.clone());
        events::ProviderUpdated { owner, name, country }.publish(&env);
    }

    pub fn update_provider_category(
        env: Env,
        owner: Address,
        category: crate::types::ProviderCategory,
    ) {
        owner.require_auth();
        storage::update_provider_category(&env, &owner, category.clone());
        events::ProviderCategoryChanged { provider: owner, category }.publish(&env);
    }

    pub fn set_provider_status(
        env: Env,
        caller: Address,
        provider_addr: Address,
        status: ProviderStatus,
        reason_code: u32,
    ) {
        caller.require_auth();
        storage::set_provider_status(&env, &caller, &provider_addr, status.clone(), reason_code);
        events::ProviderStatusChanged {
            provider: provider_addr,
            status,
            reason_code,
        }
        .publish(&env);
    }

    pub fn set_verification_evidence(
        env: Env,
        caller: Address,
        provider_addr: Address,
        evidence_hash: BytesN<32>,
    ) {
        caller.require_auth();
        storage::set_verification_evidence(&env, &caller, &provider_addr, &evidence_hash);
        events::VerificationEvidenceSet {
            provider: provider_addr,
            evidence_hash,
        }
        .publish(&env);
    }

    pub fn upsert_service(
        env: Env,
        provider_addr: Address,
        code: u32,
        label: String,
        price: i128,
    ) {
        provider_addr.require_auth();
        storage::upsert_service(&env, &provider_addr, code, label.clone(), price);
        events::ServiceUpserted {
            provider: provider_addr,
            code,
            label,
            price,
        }
        .publish(&env);
    }

    pub fn schedule_service_price(
        env: Env,
        provider_addr: Address,
        code: u32,
        price: i128,
        effective_at: u64,
    ) {
        provider_addr.require_auth();
        storage::schedule_service_price(&env, &provider_addr, code, price, effective_at);
        events::ServicePriceScheduled {
            provider: provider_addr,
            code,
            price,
            effective_at,
        }
        .publish(&env);
    }

    pub fn remove_service(env: Env, provider_addr: Address, code: u32) {
        provider_addr.require_auth();
        storage::remove_service(&env, &provider_addr, code);
        events::ServiceRemoved {
            provider: provider_addr,
            code,
        }
        .publish(&env);
    }

    pub fn set_service_available(
        env: Env,
        provider_addr: Address,
        code: u32,
        available: bool,
    ) {
        provider_addr.require_auth();
        storage::set_service_available(&env, &provider_addr, code, available);
        events::ServiceAvailabilityChanged {
            provider: provider_addr,
            code,
            available,
        }
        .publish(&env);
    }

    pub fn set_capacity(env: Env, provider_addr: Address, max_outstanding: u32) {
        provider_addr.require_auth();
        storage::set_capacity(&env, &provider_addr, max_outstanding);
        events::CapacityChanged {
            provider: provider_addr,
            max_outstanding,
        }
        .publish(&env);
    }

    pub fn add_attester(env: Env, admin: Address, attester: Address) {
        admin.require_auth();
        storage::require_admin(&env, &admin);
        storage::add_attester(&env, &attester);
        events::AttesterAdded { attester }.publish(&env);
    }

    pub fn remove_attester(env: Env, admin: Address, attester: Address) {
        admin.require_auth();
        storage::require_admin(&env, &admin);
        storage::remove_attester(&env, &attester);
        events::AttesterRemoved { attester }.publish(&env);
    }

    pub fn add_verifier(env: Env, admin: Address, verifier: Address) {
        admin.require_auth();
        storage::require_admin(&env, &admin);
        storage::add_verifier(&env, &verifier);
        events::VerifierAdded { verifier }.publish(&env);
    }

    pub fn remove_verifier(env: Env, admin: Address, verifier: Address) {
        admin.require_auth();
        storage::require_admin(&env, &admin);
        storage::remove_verifier(&env, &verifier);
        events::VerifierRemoved { verifier }.publish(&env);
    }
}
