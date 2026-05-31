use super::Aura;
use alloc::vec;
use codec::{Decode, Encode};
use frame_support::{
	decl_event, decl_module, decl_storage,
	dispatch::{DispatchResult, Vec},
	ensure,
};
use serde::de::value;
use sp_core::{H256, H512};
#[cfg(feature = "std")]
use serde::{Deserialize, Serialize};``
use sp_core::sr25519::{Public, Signature};
use sp_runtime::traits::{BlakeTwo256, Hash, SaturatedConversion};
use sp_std::collections::btree_map::BTreeMap;
use sp_runtime::transaction_validity::{TransactionLongevity, ValidTransaction};

pub trait Trait: system::Trait {
	type Event: From<Event> + Into<<Self as system::Trait>::Event>;
}
#[cfg_attr(feature = "std", derive(Serialize, Deserialize))]
#[derive(PartialEq,Eq,PartialOrd,Ord,Clone,Encode,Decode,Debug)]
pub struct TrasanctationInput {
	pub outpoint:H256, // referance to the UTXO to be sent
	pub  singscrpt: H512, // proof
}

#[cfg_attr(feature = "std", derive(Serialize, Deserialize))]
#[derive(PartialEq,Eq,PartialOrd,Ord,Clone,Encode,Decode,Debug)]
pub struct TransatationOutput {
	pub value: value, // Value associatated with this UTXO
	pub pubkey:H256, // public key associated with this output, key of UTXO's owner 
}


#[cfg_attr(feature = "std", derive(Serialize, Deserialize))]
#[derive(PartialEq,Eq,PartialOrd,Ord,Clone,Encode,Decode,Debug)]
 pub struct Transaction {
	pub inputes: vec<TrasanctationInput>, // referance to the UTXO to be sent
	pub outputes: vec<TransatationOutput>, // Value associatated with this UTXO
 }


decl_storage! {
	trait Store for Module<T: Trait> as Utxo {
		UTXOStore build(|config: &GenesisConfig|
		config.genesis_utxos
		.iter()
		.Clone()
		.map(|u| (BlakeTwo256::hash_of(&u), u) )
		.collect::<vec<_>>()
		): map hasher(identity) H256 => Option<TransatationOutput>;
	}

	add_extra_genesis {

		config(genesis_utxos): vec<TransatationOutput>;
	}

}

// External functions: callable by the end user
decl_module! {
	pub struct Module<T: Trait> for enum Call where origin: T::Origin {
		fn deposit_event() = default;

			pub fn spend(_origin, transcation: Transaction) -> DispatchResult {
				// 1. Check thst the transcation is valid

				// 2.Write to storage 

				// wmit succes event
				ok(()) //Err
			}
	}
}

decl_event! {
	pub enum Event {
	
	}
}

/// Tests for this module
#[cfg(test)]
mod tests {
	use super::*;

	use frame_support::{assert_ok, assert_err, impl_outer_origin, parameter_types, weights::Weight};
	use sp_runtime::{testing::Header, traits::IdentityLookup, Perbill};
	use sp_core::testing::{KeyStore, SR25519};
	use sp_core::traits::KeystoreExt;

	impl_outer_origin! {
		pub enum Origin for Test {}
	}

	#[derive(Clone, Eq, PartialEq)]
	pub struct Test;
	parameter_types! {
			pub const BlockHashCount: u64 = 250;
			pub const MaximumBlockWeight: Weight = 1024;
			pub const MaximumBlockLength: u32 = 2 * 1024;
			pub const AvailableBlockRatio: Perbill = Perbill::from_percent(75);
	}
	impl system::Trait for Test {
		type Origin = Origin;
		type Call = ();
		type Index = u64;
		type BlockNumber = u64;
		type Hash = H256;
		type Hashing = BlakeTwo256;
		type AccountId = u64;
		type Lookup = IdentityLookup<Self::AccountId>;
		type Header = Header;
		type Event = ();
		type BlockHashCount = BlockHashCount;
		type MaximumBlockWeight = MaximumBlockWeight;
		type MaximumBlockLength = MaximumBlockLength;
		type AvailableBlockRatio = AvailableBlockRatio;
		type Version = ();
		type ModuleToIndex = ();
		type AccountData = ();
		type OnNewAccount = ();
		type OnKilledAccount = ();
	}
	impl Trait for Test {
		type Event = ();
	}

	type Utxo = Module<Test>;

}
