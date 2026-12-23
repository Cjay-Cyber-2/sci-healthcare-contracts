use crate::storage::{self, extend_instance, read_capacity, read_provider, read_service};
use crate::types::{Provider, ProviderCategory, RegistryError, ServiceItem};
use crate::Registry;
use soroban_sdk::{Address, Env, Vec};

impl Registry {
    pub fn get_provider(env: Env, provider_addr: Address) -> Result<Provider, RegistryError> {
        extend_instance(&env);
        read_provider(&env, &provider_addr)
    }

    pub fn get_service(
        env: Env,
        provider_addr: Address,
        code: u32,
    ) -> Result<ServiceItem, RegistryError> {
        extend_instance(&env);
        let item = read_service(&env, &provider_addr, code)?;
        Ok(item)
    }

    pub fn get_capacity(env: Env, provider_addr: Address) -> Result<u32, RegistryError> {
        extend_instance(&env);
        read_provider(&env, &provider_addr)?;
        Ok(read_capacity(&env, &provider_addr))
    }

    pub fn list_providers(
        env: Env,
        start_index: u32,
        limit: u32,
    ) -> Result<Vec<(Address, Provider)>, RegistryError> {
        extend_instance(&env);
        let count = storage::read_provider_count(&env);
        if start_index >= count {
            return Ok(Vec::new(&env));
    }
        let actual_limit = std::cmp::min(limit, storage::MAX_PROVIDERS_PAGE);
        let end = std::cmp::min(start_index + actual_limit, count);
        let mut result = Vec::new(&env);
        for i in start_index..end {
            if let Some(addr) = storage::read_provider_at(&env, i) {
                if let Ok(provider) = read_provider(&env, &addr) {
                    result.push_back((addr, provider));
                }
            }
        }
        Ok(result)
    }

    pub fn providers_in(
        env: Env,
        country: String,
        start_index: u32,
        limit: u32,
    ) -> Result<Vec<(Address, Provider)>, RegistryError> {
        extend_instance(&env);
        let country_bytes = country.to_bytes();
        if country_bytes.len() != 2 || !country_bytes.iter().all(|byte| byte.is_ascii_uppercase()) {
            return Err(RegistryError::InvalidCountry);
        }
        let count = storage::read_country_count(&env, &country);
        if start_index >= count {
            return Ok(Vec::new(&env));
        }
        let actual_limit = std::cmp::min(limit, storage::MAX_PROVIDERS_PAGE);
        let end = std::cmp::min(start_index + actual_limit, count);
        let mut result = Vec::new(&env);
        for i in start_index..end {
            if let Some(addr) = storage::read_country_at(&env, &country, i) {
                if let Ok(provider) = read_provider(&env, &addr) {
                    result.push_back((addr, provider));
                }
            }
        }
        Ok(result)
    }

    pub fn is_attester(env: Env, attester: Address) -> bool {
        extend_instance(&env);
        storage::read_attester(&env, &attester)
    }

    pub fn is_verifier(env: Env, verifier: Address) -> bool {
        extend_instance(&env);
        storage::read_verifier(&env, &verifier)
    }
}
