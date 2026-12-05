use std::{
    io,
    ptr::{null, null_mut},
    slice,
};

use windows_sys::Win32::Foundation::{CRYPT_E_NOT_FOUND, ERROR_NO_MORE_FILES};
use windows_sys::Win32::Security::Cryptography::{
    CERT_STORE_ADD_NEW, CERT_STORE_PROV_SYSTEM_REGISTRY_W, CERT_SYSTEM_STORE_CURRENT_USER,
    CertAddEncodedCertificateToStore, CertCloseStore, CertDeleteCertificateFromStore,
    CertEnumCertificatesInStore, CertFreeCertificateContext, CertOpenStore, HCERTSTORE,
    X509_ASN_ENCODING,
};

use super::TrustChange;
use crate::error::Result;

struct RootStore(HCERTSTORE);

impl RootStore {
    fn open() -> Result<Self> {
        let name: Vec<u16> = "ROOT".encode_utf16().chain([0]).collect();
        let handle = unsafe {
            CertOpenStore(
                CERT_STORE_PROV_SYSTEM_REGISTRY_W,
                0,
                0,
                CERT_SYSTEM_STORE_CURRENT_USER,
                name.as_ptr().cast(),
            )
        };
        if handle.is_null() {
            return Err(io::Error::last_os_error().into());
        }
        Ok(Self(handle))
    }
}

impl Drop for RootStore {
    fn drop(&mut self) {
        unsafe { CertCloseStore(self.0, 0) };
    }
}

pub fn change(der: &[u8], change: TrustChange) -> Result<()> {
    let store = RootStore::open()?;
    let mut previous = null();
    loop {
        let context = unsafe { CertEnumCertificatesInStore(store.0, previous) };
        if context.is_null() {
            let error = io::Error::last_os_error();
            if !matches!(error.raw_os_error(), Some(code) if code == CRYPT_E_NOT_FOUND || code == ERROR_NO_MORE_FILES as i32)
            {
                return Err(error.into());
            }
            break;
        }
        let encoded = unsafe {
            slice::from_raw_parts((*context).pbCertEncoded, (*context).cbCertEncoded as usize)
        };
        if encoded == der {
            match change {
                TrustChange::Install => {
                    unsafe { CertFreeCertificateContext(context) };
                    println!("Local CA is already trusted by the current Windows user.");
                }
                TrustChange::Remove => {
                    if unsafe { CertDeleteCertificateFromStore(context) } == 0 {
                        return Err(io::Error::last_os_error().into());
                    }
                    println!("Local CA removed from the current Windows user's trusted roots.");
                }
            }
            return Ok(());
        }
        previous = context;
    }
    match change {
        TrustChange::Install => {
            let size = u32::try_from(der.len())?;
            let added = unsafe {
                CertAddEncodedCertificateToStore(
                    store.0,
                    X509_ASN_ENCODING,
                    der.as_ptr(),
                    size,
                    CERT_STORE_ADD_NEW,
                    null_mut(),
                )
            };
            if added == 0 {
                return Err(io::Error::last_os_error().into());
            }
            println!("Local CA installed in the current Windows user's trusted roots.");
        }
        TrustChange::Remove => {
            println!("Local CA is not present in the current Windows user's trusted roots.");
        }
    }
    Ok(())
}
