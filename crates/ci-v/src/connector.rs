use ci_v_link::driver::Driver;

use crate::radio::Model;

/// Connector permette di connettere una specifica radio con il rispettivo
/// controller.
pub trait Connector<M: Model> {
    type Driver: Driver;
    type Error: core::error::Error;

    fn connect(&self) -> Result<Self::Driver, Self::Error>;
}
