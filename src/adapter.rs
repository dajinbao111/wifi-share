use std::fmt;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::NetworkManagement::IpHelper::{
    ConvertInterfaceGuidToLuid, ConvertInterfaceLuidToIndex, GetAdaptersAddresses,
    GAA_FLAG_INCLUDE_GATEWAYS, IP_ADAPTER_ADDRESSES_LH,
};
use windows::Win32::NetworkManagement::Ndis::NET_LUID_LH;
use windows::Win32::NetworkManagement::Ndis::IF_OPER_STATUS;
use windows::Win32::Networking::WinSock::{ADDRESS_FAMILY, AF_UNSPEC};

use crate::error::WifiShareError;

#[derive(Debug)]
pub struct AdapterInfo {
    pub index: u32,
    pub name: String,
    pub adapter_type: AdapterType,
    pub connected: bool,
    pub has_internet: bool,
    pub supports_hotspot: bool,
    pub ipv4_address: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AdapterType {
    Ethernet,
    WiFi,
    Virtual,
}

impl fmt::Display for AdapterType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AdapterType::Ethernet => write!(f, "Ethernet"),
            AdapterType::WiFi => write!(f, "WiFi"),
            AdapterType::Virtual => write!(f, "Virtual"),
        }
    }
}

const IF_TYPE_ETHERNET_CSMACD: u32 = 6;
const IF_TYPE_IEEE80211: u32 = 71;
const IF_TYPE_SOFTWARE_LOOPBACK: u32 = 24;

pub fn enumerate_adapters() -> anyhow::Result<Vec<AdapterInfo>> {
    let mut buf_size: u32 = 0;
    let family: u32 = AF_UNSPEC.0 as u32;

    unsafe {
        let _ = GetAdaptersAddresses(family, GAA_FLAG_INCLUDE_GATEWAYS, None, None, &mut buf_size);
    }

    let mut buffer = vec![0u8; buf_size as usize];
    let adapters_ptr: *mut IP_ADAPTER_ADDRESSES_LH = buffer.as_mut_ptr() as *mut _;

    let result = unsafe {
        GetAdaptersAddresses(
            family,
            GAA_FLAG_INCLUDE_GATEWAYS,
            None,
            Some(adapters_ptr),
            &mut buf_size,
        )
    };

    if result != 0 {
        return Err(anyhow::anyhow!("GetAdaptersAddresses failed: {:?}", result));
    }

    let internet_index = check_internet_connectivity().ok().flatten();
    let hotspot_indices = check_hosted_network_support().unwrap_or_default();

    let mut list = Vec::new();
    let mut current = adapters_ptr;
    while !current.is_null() {
        let a = unsafe { &*current };
        let if_type = a.IfType;

        if if_type == IF_TYPE_SOFTWARE_LOOPBACK {
            current = a.Next;
            continue;
        }

        let adapter_type = match if_type {
            IF_TYPE_ETHERNET_CSMACD => AdapterType::Ethernet,
            IF_TYPE_IEEE80211 => AdapterType::WiFi,
            _ => AdapterType::Virtual,
        };

        let index = unsafe { a.Anonymous1.Anonymous.IfIndex };
        let name = unsafe { a.FriendlyName.to_string()? };
        let connected = a.OperStatus == IF_OPER_STATUS(1);
        let has_internet = internet_index == Some(index);
        let supports_hotspot = hotspot_indices.contains(&index);
        let ipv4_address = extract_ipv4_address(a.FirstUnicastAddress);

        list.push(AdapterInfo {
            index,
            name,
            adapter_type,
            connected,
            has_internet,
            supports_hotspot,
            ipv4_address,
        });

        current = a.Next;
    }

    Ok(list)
}

fn extract_ipv4_address(
    addr: *mut windows::Win32::NetworkManagement::IpHelper::IP_ADAPTER_UNICAST_ADDRESS_LH,
) -> Option<String> {
    let mut current = addr;
    while !current.is_null() {
        let a = unsafe { &*current };
        let sockaddr = unsafe { &*a.Address.lpSockaddr };
        if sockaddr.sa_family == ADDRESS_FAMILY(windows::Win32::Networking::WinSock::AF_INET.0 as u16) {
            let sin = unsafe {
                &*(a.Address.lpSockaddr as *const windows::Win32::Networking::WinSock::SOCKADDR_IN)
            };
            let bytes = unsafe { sin.sin_addr.S_un.S_addr }.to_ne_bytes();
            return Some(format!(
                "{}.{}.{}.{}",
                bytes[0], bytes[1], bytes[2], bytes[3]
            ));
        }
        current = a.Next;
    }
    None
}

fn check_internet_connectivity() -> anyhow::Result<Option<u32>> {
    use windows::Networking::Connectivity::NetworkInformation;

    let profile = match NetworkInformation::GetInternetConnectionProfile() {
        Ok(p) => p,
        Err(_) => return Ok(None),
    };

    let network_adapter = match profile.NetworkAdapter() {
        Ok(a) => a,
        Err(_) => return Ok(None),
    };

    let guid = network_adapter.NetworkAdapterId()?;
    let mut luid = NET_LUID_LH::default();
    unsafe {
        ConvertInterfaceGuidToLuid(&guid, &mut luid).ok()?;
    }
    let mut index: u32 = 0;
    unsafe {
        ConvertInterfaceLuidToIndex(&luid, &mut index).ok()?;
    }
    Ok(Some(index))
}

fn check_hosted_network_support() -> anyhow::Result<Vec<u32>> {
    use windows::Win32::NetworkManagement::WiFi::{
        WlanCloseHandle, WlanEnumInterfaces, WlanFreeMemory, WlanHostedNetworkQueryStatus,
        WlanOpenHandle, WLAN_HOSTED_NETWORK_STATE, WLAN_INTERFACE_INFO_LIST,
    };

    let mut negotiated_version: u32 = 0;
    let mut client_handle: HANDLE = HANDLE::default();

    let err = unsafe { WlanOpenHandle(2, None, &mut negotiated_version, &mut client_handle) };
    if err != 0 {
        return Ok(Vec::new());
    }

    // wlan_hosted_network_unavailable (0) means the driver does not support Hosted Network.
    let mut status_ptr = std::ptr::null_mut();
    let status_err = unsafe { WlanHostedNetworkQueryStatus(client_handle, &mut status_ptr, None) };
    let hosted_network_supported = if status_err == 0 && !status_ptr.is_null() {
        let state = unsafe { (*status_ptr).HostedNetworkState };
        unsafe { WlanFreeMemory(status_ptr as *const _) };
        state != WLAN_HOSTED_NETWORK_STATE(0)
    } else {
        false
    };

    if !hosted_network_supported {
        unsafe { WlanCloseHandle(client_handle, None) };
        return Ok(Vec::new());
    }

    let mut interface_list: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();
    let err = unsafe { WlanEnumInterfaces(client_handle, None, &mut interface_list) };
    if err != 0 {
        unsafe { WlanCloseHandle(client_handle, None) };
        return Ok(Vec::new());
    }

    let mut wifi_indices = Vec::new();
    if !interface_list.is_null() {
        let list = unsafe { &*interface_list };
        for i in 0..list.dwNumberOfItems {
            let info = &list.InterfaceInfo[i as usize];
            let guid = info.InterfaceGuid;
            let mut luid = NET_LUID_LH::default();
            unsafe {
                if ConvertInterfaceGuidToLuid(&guid, &mut luid).is_err() {
                    continue;
                }
            }
            let mut index: u32 = 0;
            unsafe {
                if ConvertInterfaceLuidToIndex(&luid, &mut index).is_err() {
                    continue;
                }
            }
            wifi_indices.push(index);
        }
        unsafe { WlanFreeMemory(interface_list as *const _) };
    }

    unsafe { WlanCloseHandle(client_handle, None) };

    Ok(wifi_indices)
}

pub fn find_adapters<'a>(
    share: Option<&str>,
    hotspot: Option<&str>,
    adapters: &'a [AdapterInfo],
) -> anyhow::Result<(&'a AdapterInfo, &'a AdapterInfo)> {
    let share_adapter = match share {
        Some(name_or_idx) => adapters
            .iter()
            .find(|a| {
                a.name.eq_ignore_ascii_case(name_or_idx)
                    || a.index.to_string() == name_or_idx
            })
            .ok_or_else(|| WifiShareError::AdapterNotFound(name_or_idx.to_string()))?,
        None => adapters
            .iter()
            .find(|a| a.has_internet)
            .ok_or(WifiShareError::NoInternetAdapter)?,
    };

    let hotspot_adapter = match hotspot {
        Some(name_or_idx) => adapters
            .iter()
            .find(|a| {
                a.name.eq_ignore_ascii_case(name_or_idx)
                    || a.index.to_string() == name_or_idx
            })
            .ok_or_else(|| WifiShareError::AdapterNotFound(name_or_idx.to_string()))?,
        None => adapters
            .iter()
            .find(|a| a.adapter_type == AdapterType::WiFi && a.supports_hotspot)
            .ok_or(WifiShareError::NoHotspotAdapter)?,
    };

    Ok((share_adapter, hotspot_adapter))
}
