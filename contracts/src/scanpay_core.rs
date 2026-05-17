#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env, Symbol, Vec};

/// Core ScanPay contract with admin management, pause functionality, and upgrade support
#[contract]
pub struct ScanPayCore;

// Storage keys
#[contracttype]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DataKey {
    Admin = 0,
    Paused = 1,
    UpgradeAuthority = 2,
}

// Error definitions
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    NotAuthorized = 3,
    AlreadyPaused = 4,
    NotPaused = 5,
    InvalidUpgrade = 6,
}

// Event definitions
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Event {
    Initialized(Address),
    AdminChanged(Address, Address),
    Paused(Address),
    Unpaused(Address),
    UpgradeAuthorized(Address, Address),
    UpgradeExecuted(Address),
}

impl ScanPayCore {
    // Storage helpers
    fn get_admin(env: &Env) -> Option<Address> {
        env.storage().instance().get(&DataKey::Admin)
    }

    fn set_admin(env: &Env, admin: &Address) {
        env.storage().instance().set(&DataKey::Admin, admin);
    }

    fn get_paused(env: &Env) -> bool {
        env.storage()
            .instance()
            .get(&DataKey::Paused)
            .unwrap_or(false)
    }

    fn set_paused(env: &Env, paused: bool) {
        env.storage().instance().set(&DataKey::Paused, paused);
    }

    fn get_upgrade_authority(env: &Env) -> Option<Address> {
        env.storage().instance().get(&DataKey::UpgradeAuthority)
    }

    fn set_upgrade_authority(env: &Env, authority: &Address) {
        env.storage().instance().set(&DataKey::UpgradeAuthority, authority);
    }

    fn require_admin(env: &Env) -> Result<Address, Error> {
        let admin = Self::get_admin(env).ok_or(Error::NotInitialized)?;
        if admin != env.current_contract_address() {
            let invoker = env.current_contract_address();
            if admin != invoker {
                return Err(Error::NotAuthorized);
            }
        }
        Ok(admin)
    }

    fn require_initialized(env: &Env) -> Result<(), Error> {
        if Self::get_admin(env).is_none() {
            return Err(Error::NotInitialized);
        }
        Ok(())
    }

    fn require_not_paused(env: &Env) -> Result<(), Error> {
        if Self::get_paused(env) {
            return Err(Error::AlreadyPaused);
        }
        Ok(())
    }

    fn emit_event(env: &Env, event: Event) {
        let topics = (Symbol::short("SCANPAY"),);
        let event_data = match event {
            Event::Initialized(admin) => (Symbol::short("INITIALIZED"), admin),
            Event::AdminChanged(old, new) => (Symbol::short("ADMIN_CHANGED"), old, new),
            Event::Paused(admin) => (Symbol::short("PAUSED"), admin),
            Event::Unpaused(admin) => (Symbol::short("UNPAUSED"), admin),
            Event::UpgradeAuthorized(admin, authority) => {
                (Symbol::short("UPGRADE_AUTHORIZED"), admin, authority)
            }
            Event::UpgradeExecuted(admin) => (Symbol::short("UPGRADE_EXECUTED"), admin),
        };
        env.events().publish(topics, event_data);
    }
}

#[contractimpl]
impl ScanPayCore {
    /// Initialize the contract with an admin address
    pub fn initialize(env: Env, admin: Address) -> Result<(), Error> {
        if Self::get_admin(&env).is_some() {
            return Err(Error::AlreadyInitialized);
        }

        admin.require_auth();
        Self::set_admin(&env, &admin);
        Self::set_paused(&env, false);
        
        Self::emit_event(&env, Event::Initialized(admin));
        
        Ok(())
    }

    /// Get the current admin address
    pub fn get_admin(env: Env) -> Option<Address> {
        Self::get_admin(&env)
    }

    /// Transfer admin rights to a new address
    pub fn set_admin(env: Env, new_admin: Address) -> Result<(), Error> {
        Self::require_initialized(&env)?;
        
        let current_admin = Self::require_admin(&env)?;
        current_admin.require_auth();
        
        new_admin.require_auth();
        
        let old_admin = Self::get_admin(&env).unwrap();
        Self::set_admin(&env, &new_admin);
        
        Self::emit_event(&env, Event::AdminChanged(old_admin, new_admin));
        
        Ok(())
    }

    /// Check if the contract is paused
    pub fn is_paused(env: Env) -> bool {
        Self::get_paused(&env)
    }

    /// Pause the contract (admin only)
    pub fn pause(env: Env) -> Result<(), Error> {
        Self::require_initialized(&env)?;
        
        let admin = Self::require_admin(&env)?;
        admin.require_auth();
        
        if Self::get_paused(&env) {
            return Err(Error::AlreadyPaused);
        }
        
        Self::set_paused(&env, true);
        Self::emit_event(&env, Event::Paused(admin));
        
        Ok(())
    }

    /// Unpause the contract (admin only)
    pub fn unpause(env: Env) -> Result<(), Error> {
        Self::require_initialized(&env)?;
        
        let admin = Self::require_admin(&env)?;
        admin.require_auth();
        
        if !Self::get_paused(&env) {
            return Err(Error::NotPaused);
        }
        
        Self::set_paused(&env, false);
        Self::emit_event(&env, Event::Unpaused(admin));
        
        Ok(())
    }

    /// Get the upgrade authority address
    pub fn get_upgrade_authority(env: Env) -> Option<Address> {
        Self::get_upgrade_authority(&env)
    }

    /// Set the upgrade authority (admin only)
    pub fn set_upgrade_authority(env: Env, authority: Address) -> Result<(), Error> {
        Self::require_initialized(&env)?;
        
        let admin = Self::require_admin(&env)?;
        admin.require_auth();
        
        Self::set_upgrade_authority(&env, &authority);
        Self::emit_event(&env, Event::UpgradeAuthorized(admin, authority));
        
        Ok(())
    }

    /// Upgrade the contract to a new implementation
    pub fn upgrade(env: Env, new_wasm_hash: Vec<u8>) -> Result<(), Error> {
        Self::require_initialized(&env)?;
        Self::require_not_paused(&env)?;
        
        let upgrade_authority = Self::get_upgrade_authority(&env)
            .ok_or(Error::InvalidUpgrade)?;
        upgrade_authority.require_auth();
        
        // In a real implementation, this would call the Soroban upgrade function
        // For now, we emit an event to simulate the upgrade
        Self::emit_event(&env, Event::UpgradeExecuted(upgrade_authority));
        
        Ok(())
    }

    /// Get contract version
    pub fn version(env: Env) -> u32 {
        1
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{Address, Env};

    #[test]
    fn test_initialize() {
        let env = Env::default();
        let admin = Address::generate(&env);
        
        assert!(ScanPayCore::initialize(env.clone(), admin.clone()).is_ok());
        assert_eq!(ScanPayCore::get_admin(env.clone()), Some(admin));
    }

    #[test]
    fn test_double_initialize() {
        let env = Env::default();
        let admin = Address::generate(&env);
        
        assert!(ScanPayCore::initialize(env.clone(), admin.clone()).is_ok());
        assert_eq!(
            ScanPayCore::initialize(env.clone(), admin),
            Err(Error::AlreadyInitialized)
        );
    }

    #[test]
    fn test_pause_unpause() {
        let env = Env::default();
        let admin = Address::generate(&env);
        
        ScanPayCore::initialize(env.clone(), admin.clone()).unwrap();
        
        assert!(!ScanPayCore::is_paused(env.clone()));
        assert!(ScanPayCore::pause(env.clone()).is_ok());
        assert!(ScanPayCore::is_paused(env.clone()));
        assert!(ScanPayCore::unpause(env.clone()).is_ok());
        assert!(!ScanPayCore::is_paused(env.clone()));
    }

    #[test]
    fn test_set_admin() {
        let env = Env::default();
        let admin1 = Address::generate(&env);
        let admin2 = Address::generate(&env);
        
        ScanPayCore::initialize(env.clone(), admin1.clone()).unwrap();
        assert_eq!(ScanPayCore::get_admin(env.clone()), Some(admin1));
        
        ScanPayCore::set_admin(env.clone(), admin2.clone()).unwrap();
        assert_eq!(ScanPayCore::get_admin(env.clone()), Some(admin2));
    }

    #[test]
    fn test_version() {
        let env = Env::default();
        assert_eq!(ScanPayCore::version(env), 1);
    }
}
