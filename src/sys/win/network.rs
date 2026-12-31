//! Network helpers

use std::os::raw::c_void;

use windows_sys::{
    Win32::System::Com::{CLSCTX_ALL, CoCreateInstance},
    core::GUID,
};

use crate::{network::IpVersion, sys::win::Error};

use super::com::ComInit;

/// A set of flags that give more information about the underlying connectivity to a network
///
/// The meaning of these can be confusing. See this article for more information: <https://devblogs.microsoft.com/oldnewthing/20230112-00/?p=107700>
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Connectivity {
    /// The underlying network interfaces have no connectivity to any network.
    Disconnected = 0,
    /// There is connectivity to a network, but the service cannot detect any IPv4 Network Traffic.
    Ipv4Notraffic = 0x1,
    /// There is connectivity to a network, but the service cannot detect any IPv6 Network Traffic.
    Ipv6Notraffic = 0x2,
    /// There is connectivity to the local subnet using the IPv4 protocol.
    Ipv4Subnet = 0x10,
    /// There is connectivity to a routed network using the IPv4 protocol.
    Ipv4Localnetwork = 0x20,
    /// There is connectivity to the Internet using the IPv4 protocol.
    Ipv4Internet = 0x40,
    /// There is connectivity to the local subnet using the IPv6 protocol.
    Ipv6Subnet = 0x100,
    /// There is connectivity to a local network using the IPv6 protocol.
    Ipv6Localnetwork = 0x200,
    /// There is connectivity to the Internet using the IPv6 protocol.
    Ipv6Internet = 0x400,
}

impl Connectivity {
    #[must_use]
    /// Gets the current connectivity to a network.
    ///
    /// # Panics
    /// - If the underlying [`Connectivity::try_get()`] method returns an error
    pub fn get() -> Self {
        Self::try_get().unwrap()
    }

    /// Tries to get the current connectivity to a network.
    ///
    /// # Errors
    /// - Can fail for any of the many reasons the internal windows API could fail
    /// - Can fail if the network result is invalid
    pub fn try_get() -> Result<Self, Error> {
        unsafe {
            let manager = get_networklist_manager();
            get_connectivity(manager)
        }
    }

    #[must_use]
    /// Gets the version of the connected network
    ///
    /// Returns `None` if the version could not be determined.
    pub fn ip_version(&self) -> Option<IpVersion> {
        match self {
            Connectivity::Ipv4Internet
            | Connectivity::Ipv4Localnetwork
            | Connectivity::Ipv4Subnet
            | Connectivity::Ipv4Notraffic => Some(IpVersion::V4),
            Connectivity::Ipv6Internet
            | Connectivity::Ipv6Localnetwork
            | Connectivity::Ipv6Subnet
            | Connectivity::Ipv6Notraffic => Some(IpVersion::V6),
            Connectivity::Disconnected => None,
        }
    }
}

impl TryFrom<i32> for Connectivity {
    type Error = Error;

    fn try_from(connectivity: i32) -> Result<Self, Self::Error> {
        pub const NLM_CONNECTIVITY_DISCONNECTED: i32 = 0;
        pub const NLM_CONNECTIVITY_IPV4_INTERNET: i32 = 64;
        pub const NLM_CONNECTIVITY_IPV4_LOCALNETWORK: i32 = 32;
        pub const NLM_CONNECTIVITY_IPV4_NOTRAFFIC: i32 = 1;
        pub const NLM_CONNECTIVITY_IPV4_SUBNET: i32 = 16;
        pub const NLM_CONNECTIVITY_IPV6_INTERNET: i32 = 1024;
        pub const NLM_CONNECTIVITY_IPV6_LOCALNETWORK: i32 = 512;
        pub const NLM_CONNECTIVITY_IPV6_NOTRAFFIC: i32 = 2;
        pub const NLM_CONNECTIVITY_IPV6_SUBNET: i32 = 256;

        Ok(match connectivity {
            NLM_CONNECTIVITY_DISCONNECTED => Connectivity::Disconnected,
            NLM_CONNECTIVITY_IPV4_INTERNET => Connectivity::Ipv4Internet,
            NLM_CONNECTIVITY_IPV4_LOCALNETWORK => Connectivity::Ipv4Localnetwork,
            NLM_CONNECTIVITY_IPV4_SUBNET => Connectivity::Ipv4Subnet,
            NLM_CONNECTIVITY_IPV6_INTERNET => Connectivity::Ipv6Internet,
            NLM_CONNECTIVITY_IPV6_LOCALNETWORK => Connectivity::Ipv6Localnetwork,
            NLM_CONNECTIVITY_IPV6_NOTRAFFIC => Connectivity::Ipv6Notraffic,
            NLM_CONNECTIVITY_IPV6_SUBNET => Connectivity::Ipv6Subnet,
            NLM_CONNECTIVITY_IPV4_NOTRAFFIC => Connectivity::Ipv4Notraffic,
            c => Err(Error::InvalidNetwork(c))?,
        })
    }
}

#[must_use]
/// Gets the [`INetworkListManager`] COM interface class GUID.
///
/// Not reccomended for use directly, but rather though the [`Connectivity`] enum
///
/// # Errors
/// - Failure to create com instance
///
/// # Safety
/// - Interacts with windows api
pub unsafe fn get_networklist_manager() -> *mut c_void {
    static NLM_CLSID: GUID = GUID::from_u128(0xdcb00c01_570f_4a9b_8d69_199fdba5723b);
    static INLM_IID: GUID = GUID::from_u128(0xdcb00000_570f_4a9b_8d69_199fdba5723b);

    unsafe { ComInit::init() };

    let mut nlm = core::ptr::null_mut();
    unsafe {
        CoCreateInstance(
            &raw const NLM_CLSID,
            core::ptr::null_mut(),
            CLSCTX_ALL,
            &raw const INLM_IID,
            &raw mut nlm,
        );
    }
    nlm
}

/// Gets the current connectivity to a network.
///
/// Not reccomended for use directly, but rather though the [`Connectivity`] enum
///
/// # Errors
/// - Failture to get connectivity
///
/// # Safety
/// - Interacts with windows api
pub unsafe fn get_connectivity(manager: *mut c_void) -> Result<Connectivity, Error> {
    #[repr(C)]
    struct INLMVTable {
        #[allow(non_snake_case)]
        pub GetConnectivity: unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut i32,
        ) -> windows_sys::core::HRESULT,
    }

    let vtable = unsafe { &*manager.cast::<*const INLMVTable>().read_unaligned() };
    let res = core::ptr::null_mut();
    let conn = unsafe { (vtable.GetConnectivity)(manager, res) };
    conn.try_into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_manager() {
        assert!(!unsafe { get_networklist_manager() }.is_null());
    }
}
