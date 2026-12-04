use num_derive::FromPrimitive;

/// Builtin actor type IDs are the one-based positions of actors in the bundle manifest.
#[derive(PartialEq, Eq, Clone, Copy, PartialOrd, Ord, FromPrimitive, Debug)]
#[repr(i32)]
pub enum Type {
    System = 1,
    Init = 2,
    Cron = 3,
    Account = 4,
    Power = 5,
    Miner = 6,
    Market = 7,
    PaymentChannel = 8,
    Multisig = 9,
    Reward = 10,
    Placeholder = 11,
    EVM = 12,
    EAM = 13,
    EthAccount = 14,
}

impl Type {
    pub fn name(&self) -> &'static str {
        match *self {
            Type::System => "system",
            Type::Init => "init",
            Type::Cron => "cron",
            Type::Account => "account",
            Type::Power => "storagepower",
            Type::Miner => "storageminer",
            Type::Market => "storagemarket",
            Type::PaymentChannel => "paymentchannel",
            Type::Multisig => "multisig",
            Type::Reward => "reward",
            Type::Placeholder => "placeholder",
            Type::EVM => "evm",
            Type::EAM => "eam",
            Type::EthAccount => "ethaccount",
        }
    }

    /// Whether this code is only ever instantiated as a singleton system actor. The burnt funds
    /// singleton (f099) is a plain account, so it is identified by address, not by type.
    pub fn is_singleton(&self) -> bool {
        matches!(
            self,
            Type::System
                | Type::Init
                | Type::Reward
                | Type::Cron
                | Type::Power
                | Type::Market
                | Type::EAM
        )
    }
}
