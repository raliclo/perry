//! The certificate object of `getPeerCertificate()` and of a
//! `checkServerIdentity` callback. RSA and curve details, `infoAccess` and
//! `ext_key_usage` are absent.

use super::{ptr_value, set_rooted_object_field, string_value};
use crate::object::ObjectHeader;
use crate::value::JSValue;
use sha2::{Digest, Sha256, Sha512};
use x509_cert::der::{oid::AssociatedOid, Decode, Reader, SliceReader};
use x509_cert::ext::pkix::BasicConstraints;
use x509_cert::Certificate;

fn certificate_attr_value(atv: &x509_cert::attr::AttributeTypeAndValue) -> String {
    use x509_cert::der::Encode;
    atv.value
        .decode_as::<x509_cert::der::asn1::Utf8StringRef>()
        .map(|value| value.as_str().to_string())
        .or_else(|_| {
            atv.value
                .decode_as::<x509_cert::der::asn1::PrintableStringRef>()
                .map(|value| value.as_str().to_string())
        })
        .or_else(|_| {
            atv.value
                .decode_as::<x509_cert::der::asn1::Ia5StringRef>()
                .map(|value| value.as_str().to_string())
        })
        .unwrap_or_else(|_| {
            let bytes = atv.value.to_der().unwrap_or_default();
            String::from_utf8_lossy(bytes.get(2..).unwrap_or(&bytes)).into_owned()
        })
}

unsafe fn certificate_name_object(name: &x509_cert::name::Name) -> f64 {
    let scope = crate::gc::RuntimeHandleScope::new();
    let obj = scope.root_raw_mut_ptr(crate::object::js_object_alloc(0, 0));
    for rdn in name.iter_rdn() {
        for atv in rdn.iter() {
            let field = match atv.oid.to_string().as_str() {
                "2.5.4.3" => "CN".to_string(),
                "2.5.4.6" => "C".to_string(),
                "2.5.4.10" => "O".to_string(),
                "2.5.4.11" => "OU".to_string(),
                other => other.to_string(),
            };
            set_rooted_object_field(&obj, &field, string_value(&certificate_attr_value(atv)));
        }
    }
    obj.with_mut_ptr(|obj: *mut ObjectHeader| ptr_value(obj))
}

fn certificate_subject_alt_name(cert: &x509_cert::Certificate) -> Option<String> {
    use x509_cert::der::Decode;
    use x509_cert::ext::pkix::name::GeneralName;
    let extension = cert
        .tbs_certificate()
        .extensions()?
        .iter()
        .find(|extension| extension.extn_id.to_string() == "2.5.29.17")?;
    let san =
        x509_cert::ext::pkix::SubjectAltName::from_der(extension.extn_value.as_bytes()).ok()?;
    let values = san
        .0
        .iter()
        .filter_map(|name| match name {
            GeneralName::DnsName(value) => Some(format!("DNS:{}", value.as_str())),
            GeneralName::IpAddress(value) if value.as_bytes().len() == 4 => {
                let bytes = value.as_bytes();
                Some(format!(
                    "IP Address:{}.{}.{}.{}",
                    bytes[0], bytes[1], bytes[2], bytes[3]
                ))
            }
            GeneralName::IpAddress(value) if value.as_bytes().len() == 16 => {
                let mut bytes = [0u8; 16];
                bytes.copy_from_slice(value.as_bytes());
                Some(format!("IP Address:{}", std::net::Ipv6Addr::from(bytes)))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    (!values.is_empty()).then(|| values.join(", "))
}

/// Build the legacy certificate shape used by `TLSSocket` and by a custom
/// `checkServerIdentity` callback. This lives in the runtime (rather than the
/// TLS stdlib) because the external net archive must also work in optimized
/// programs whose direct `TLSSocket` use does not enable the stdlib TLS gate.
/// With `issuers`, consecutive DER certificates, each certificate's
/// `issuerCertificate` is the next one, and a self-issued last one's is itself.
///
/// # Safety
///
/// The runtime's heap must be initialized on this thread.
pub unsafe fn tls_legacy_certificate_object(der: &[u8], issuers: Option<&[u8]>) -> f64 {
    let Ok(leaf) = Certificate::from_der(der) else {
        return ptr_value(crate::object::js_object_alloc(0, 0));
    };
    let scope = crate::gc::RuntimeHandleScope::new();
    let object = scope.root_nanbox_f64(certificate_object(&leaf, der));
    let Some(issuers) = issuers else {
        return object.get_nanbox_f64();
    };
    let mut last = (
        leaf,
        scope.root_raw_mut_ptr(pointer(object.get_nanbox_f64())),
    );
    for der in certificates(issuers) {
        let Ok(issuer) = Certificate::from_der(der) else {
            break;
        };
        let value = certificate_object(&issuer, der);
        let issuer_object = scope.root_raw_mut_ptr(pointer(value));
        set_rooted_object_field(&last.1, "issuerCertificate", value);
        last = (issuer, issuer_object);
    }
    let (certificate, object_of_last) = last;
    let tbs = certificate.tbs_certificate();
    if tbs.issuer() == tbs.subject() {
        let itself = object_of_last.with_mut_ptr(|obj: *mut ObjectHeader| ptr_value(obj));
        set_rooted_object_field(&object_of_last, "issuerCertificate", itself);
    }
    object.get_nanbox_f64()
}

fn pointer(value: f64) -> *mut ObjectHeader {
    JSValue::from_bits(value.to_bits())
        .as_pointer::<ObjectHeader>()
        .cast_mut()
}

fn certificates(chain: &[u8]) -> Vec<&[u8]> {
    let mut found = Vec::new();
    let Ok(mut reader) = SliceReader::new(chain) else {
        return found;
    };
    while !reader.is_finished() {
        let Ok(der) = reader.tlv_bytes() else {
            break;
        };
        found.push(der);
    }
    found
}

fn extension<T: AssociatedOid + for<'a> Decode<'a>>(certificate: &Certificate) -> Option<T> {
    let mut extensions = certificate.tbs_certificate().extensions()?.iter();
    let extension = extensions.find(|extension| extension.extn_id == T::OID)?;
    T::from_der(extension.extn_value.as_bytes()).ok()
}

fn colon_hex(bytes: &[u8]) -> String {
    let pairs: Vec<String> = bytes.iter().map(|byte| format!("{byte:02X}")).collect();
    pairs.join(":")
}

/// OpenSSL's `BN_bn2hex`: a DER integer without the zero byte that only keeps
/// it positive.
fn serial_number(integer: &[u8]) -> String {
    match integer.iter().position(|byte| *byte != 0) {
        Some(start) => perry_hex::encode_upper(&integer[start..]),
        None => "0".to_string(),
    }
}

/// OpenSSL's `ASN1_TIME_print`.
fn format_time(time: &x509_cert::time::Time) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let at = time.to_date_time();
    format!(
        "{} {:>2} {:02}:{:02}:{:02} {} GMT",
        MONTHS[usize::from(at.month().clamp(1, 12)) - 1],
        at.day(),
        at.hour(),
        at.minutes(),
        at.seconds(),
        at.year(),
    )
}

unsafe fn certificate_object(cert: &Certificate, der: &[u8]) -> f64 {
    let scope = crate::gc::RuntimeHandleScope::new();
    let obj = scope.root_raw_mut_ptr(crate::object::js_object_alloc(0, 0));
    let tbs = cert.tbs_certificate();
    set_rooted_object_field(&obj, "subject", certificate_name_object(tbs.subject()));
    set_rooted_object_field(&obj, "issuer", certificate_name_object(tbs.issuer()));
    if let Some(san) = certificate_subject_alt_name(cert) {
        set_rooted_object_field(&obj, "subjectaltname", string_value(&san));
    }
    let ca = extension::<BasicConstraints>(cert).is_some_and(|constraints| constraints.ca);
    set_rooted_object_field(&obj, "ca", f64::from_bits(JSValue::bool(ca).bits()));
    let validity = tbs.validity();
    let fingerprint = |digest: &[u8]| string_value(&colon_hex(digest));
    for (name, value) in [
        ("valid_from", format_time(&validity.not_before)),
        ("valid_to", format_time(&validity.not_after)),
    ] {
        set_rooted_object_field(&obj, name, string_value(&value));
    }
    set_rooted_object_field(&obj, "fingerprint", fingerprint(&sha1::Sha1::digest(der)));
    set_rooted_object_field(&obj, "fingerprint256", fingerprint(&Sha256::digest(der)));
    set_rooted_object_field(&obj, "fingerprint512", fingerprint(&Sha512::digest(der)));
    let serial = serial_number(tbs.serial_number().as_bytes());
    set_rooted_object_field(&obj, "serialNumber", string_value(&serial));
    let raw = crate::buffer::bytes::from_slice(crate::buffer::bytes::Brand::Buffer, der);
    #[cfg(test)]
    if crate::buffer::bytes::sabotage("tls_output") {
        let ptr = JSValue::from_bits(raw.to_bits())
            .as_pointer::<crate::buffer::BufferHeader>()
            .cast_mut();
        crate::buffer::bytes::no_gc(|scope| {
            crate::buffer::bytes::bytes_mut(crate::value::js_nanbox_pointer(ptr as i64), scope)
                .unwrap()[0] ^= 1
        });
    }
    set_rooted_object_field(&obj, "raw", raw);
    obj.with_mut_ptr(|obj: *mut ObjectHeader| ptr_value(obj))
}

#[cfg(test)]
mod tests {
    use super::serial_number;

    #[test]
    fn a_serial_number_has_no_sign_byte() {
        assert_eq!(serial_number(&[0, 0xA7, 0x35]), "A735");
        assert_eq!(serial_number(&[0x0A, 0]), "0A00");
        assert_eq!(serial_number(&[0]), "0");
    }
}
