#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Configuration {
    pub session_vector: alloc::vec::Vec<capsule::signal::Session>,
}
#[rustfmt::skip]
impl ::signal::Contracted for Configuration {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-1233094098208685081i64),
        &[<::capsule::signal::Session as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
