use std::borrow::Cow;

use heed::{BoxedError, BytesDecode, BytesEncode};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::core::auth::models::{Principal, PrincipalRole};
use crate::core::session::models::SessionRecord;

pub(super) struct SessionRecordCodec;

const SESSION_RECORD_MAGIC: &[u8] = b"AMS2";

impl<'a> BytesEncode<'a> for SessionRecordCodec {
    type EItem = SessionRecord;

    fn bytes_encode(item: &'a Self::EItem) -> Result<Cow<'a, [u8]>, BoxedError> {
        if let Some(device) = &item.device {
            let mut bytes = b"AMS3".to_vec();
            bincode::serialize_into(&mut bytes, &(StoredSessionRecordRef::from_record(item),device))?;
            return Ok(Cow::Owned(bytes));
        }
        let payload = bincode::serialize(&StoredSessionRecordRef::from_record(item))?;
        let mut bytes = Vec::with_capacity(SESSION_RECORD_MAGIC.len() + payload.len());
        bytes.extend_from_slice(SESSION_RECORD_MAGIC);
        bytes.extend_from_slice(&payload);
        Ok(Cow::Owned(bytes))
    }
}

impl<'a> BytesDecode<'a> for SessionRecordCodec {
    type DItem = SessionRecord;

    fn bytes_decode(bytes: &'a [u8]) -> Result<Self::DItem, BoxedError> {
        if let Some(payload) = bytes.strip_prefix(b"AMS3") {
            let (stored, device): (StoredSessionRecord, _) = bincode::deserialize(payload)?;
            let mut record = stored.into_record()?;
            record.device = Some(device);
            return Ok(record);
        }
        if let Some(payload) = bytes.strip_prefix(SESSION_RECORD_MAGIC) {
            let stored: StoredSessionRecord = bincode::deserialize(payload)?;
            return stored.into_record();
        }
        Ok(serde_json::from_slice(bytes)?)
    }
}

#[derive(Serialize)]
struct StoredSessionRecordRef<'a> {
    principal: StoredPrincipalRef<'a>,
    created_at_nanos: Option<i128>,
    updated_at_nanos: Option<i128>,
    expires_at_nanos: Option<i128>,
}

impl<'a> StoredSessionRecordRef<'a> {
    fn from_record(record: &'a SessionRecord) -> Self {
        Self {
            principal: StoredPrincipalRef::from_principal(&record.principal),
            created_at_nanos: record.created_at.map(OffsetDateTime::unix_timestamp_nanos),
            updated_at_nanos: record.updated_at.map(OffsetDateTime::unix_timestamp_nanos),
            expires_at_nanos: record.expires_at.map(OffsetDateTime::unix_timestamp_nanos),
        }
    }
}

#[derive(Serialize)]
struct StoredPrincipalRef<'a> {
    role: u8,
    display_name: &'a str,
    legal_name: &'a str,
    ref_: &'a str,
    phone: &'a str,
    avatar_url: &'a str,
}

impl<'a> StoredPrincipalRef<'a> {
    fn from_principal(principal: &'a Principal) -> Self {
        Self {
            role: encode_role(&principal.role),
            display_name: &principal.display_name,
            legal_name: &principal.legal_name,
            ref_: &principal.ref_,
            phone: &principal.phone,
            avatar_url: &principal.avatar_url,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct StoredSessionRecord {
    principal: StoredPrincipal,
    created_at_nanos: Option<i128>,
    updated_at_nanos: Option<i128>,
    expires_at_nanos: Option<i128>,
}

impl StoredSessionRecord {
    fn into_record(self) -> Result<SessionRecord, BoxedError> {
        Ok(SessionRecord {
            device: None,
            principal: self.principal.into_principal()?,
            created_at: decode_timestamp(self.created_at_nanos)?,
            updated_at: decode_timestamp(self.updated_at_nanos)?,
            expires_at: decode_timestamp(self.expires_at_nanos)?,
        })
    }
}

#[derive(Serialize, Deserialize)]
struct StoredPrincipal {
    role: u8,
    display_name: String,
    legal_name: String,
    ref_: String,
    phone: String,
    avatar_url: String,
}

impl StoredPrincipal {
    fn into_principal(self) -> Result<Principal, BoxedError> {
        Ok(Principal {
            role: decode_role(self.role)?,
            display_name: self.display_name,
            legal_name: self.legal_name,
            ref_: self.ref_,
            phone: self.phone,
            avatar_url: self.avatar_url,
        })
    }
}

fn encode_role(role: &PrincipalRole) -> u8 {
    match role {
        PrincipalRole::Supplier => 0,
        PrincipalRole::Werka => 1,
        PrincipalRole::Customer => 2,
        PrincipalRole::Admin => 3,
        PrincipalRole::Aparatchi => 4,
        PrincipalRole::Qolipchi => 5,
        PrincipalRole::MaterialTaminotchi => 6,
        PrincipalRole::Boyoqchi => 7,
        PrincipalRole::TayyorlovMasteri => 9,
        PrincipalRole::HomashyoRezkachi => 10,
        PrincipalRole::SalesManager => 11,
        PrincipalRole::Brigader => 12,
        PrincipalRole::RezkaMaster => 13,
        PrincipalRole::Metalayzer => 14,
        PrincipalRole::Hr => 18,
        PrincipalRole::Director => 17,
        PrincipalRole::Otk => 19,
        PrincipalRole::ChiqindiQabulchi => 15,
        PrincipalRole::TayyorlovIshchisi => 16,
    }
}

fn decode_role(role: u8) -> Result<PrincipalRole, BoxedError> {
    match role {
        0 => Ok(PrincipalRole::Supplier),
        1 => Ok(PrincipalRole::Werka),
        2 => Ok(PrincipalRole::Customer),
        3 => Ok(PrincipalRole::Admin),
        4 => Ok(PrincipalRole::Aparatchi),
        5 => Ok(PrincipalRole::Qolipchi),
        6 => Ok(PrincipalRole::MaterialTaminotchi),
        7 => Ok(PrincipalRole::Boyoqchi),
        9 => Ok(PrincipalRole::TayyorlovMasteri),
        10 => Ok(PrincipalRole::HomashyoRezkachi),
        11 => Ok(PrincipalRole::SalesManager),
        12 => Ok(PrincipalRole::Brigader),
        13 => Ok(PrincipalRole::RezkaMaster),
        14 => Ok(PrincipalRole::Metalayzer),
        18 => Ok(PrincipalRole::Hr),
        17 => Ok(PrincipalRole::Director),
        19 => Ok(PrincipalRole::Otk),
        15 => Ok(PrincipalRole::ChiqindiQabulchi),
        16 => Ok(PrincipalRole::TayyorlovIshchisi),
        _ => Err("invalid stored session principal role".into()),
    }
}

#[cfg(test)]
#[test]
fn director_session_preserves_preparation_worker_code() {
    assert_eq!(decode_role(16).unwrap(), PrincipalRole::TayyorlovIshchisi);
    assert_eq!(decode_role(encode_role(&PrincipalRole::Director)).unwrap(), PrincipalRole::Director);
}

#[cfg(test)]
#[test]
fn metalayzer_session_codec_appends_a_new_role_byte() {
    assert_eq!(encode_role(&PrincipalRole::Metalayzer), 14);
    assert_eq!(decode_role(14).unwrap(), PrincipalRole::Metalayzer);
    assert_eq!(encode_role(&PrincipalRole::RezkaMaster), 13);
    assert_eq!(decode_role(13).unwrap(), PrincipalRole::RezkaMaster);
}

#[cfg(test)]
#[test]
fn raw_material_split_session_codec_preserves_existing_role_bytes() {
    assert_eq!(encode_role(&PrincipalRole::HomashyoRezkachi), 10);
    assert_eq!(decode_role(10).unwrap(), PrincipalRole::HomashyoRezkachi);
    for (byte, role) in [
        (0, PrincipalRole::Supplier),
        (1, PrincipalRole::Werka),
        (2, PrincipalRole::Customer),
        (3, PrincipalRole::Admin),
        (4, PrincipalRole::Aparatchi),
        (5, PrincipalRole::Qolipchi),
        (6, PrincipalRole::MaterialTaminotchi),
        (7, PrincipalRole::Boyoqchi),
        (9, PrincipalRole::TayyorlovMasteri),
    ] {
        assert_eq!(encode_role(&role), byte);
        assert_eq!(decode_role(byte).unwrap(), role);
    }
}

fn decode_timestamp(timestamp: Option<i128>) -> Result<Option<OffsetDateTime>, BoxedError> {
    timestamp
        .map(OffsetDateTime::from_unix_timestamp_nanos)
        .transpose()
        .map_err(Into::into)
}

#[cfg(test)]
#[test]
fn sales_manager_session_codec_uses_a_new_discriminator_without_reassigning_existing_roles() {
    assert_eq!(encode_role(&PrincipalRole::SalesManager), 11);
    assert_eq!(decode_role(11).unwrap(), PrincipalRole::SalesManager);
    assert_eq!(decode_role(10).unwrap(), PrincipalRole::HomashyoRezkachi);
    assert_eq!(decode_role(9).unwrap(), PrincipalRole::TayyorlovMasteri);
}

#[cfg(test)]
#[test]
fn brigader_session_codec_preserves_existing_role_discriminators() {
    assert_eq!(encode_role(&PrincipalRole::Brigader), 12);
    assert_eq!(decode_role(12).unwrap(), PrincipalRole::Brigader);
    assert_eq!(encode_role(&PrincipalRole::SalesManager), 11);
    assert_eq!(encode_role(&PrincipalRole::Admin), 3);
}

#[cfg(test)]
#[test]
fn otk_session_round_trips_without_reassigning_hr() {
    assert_eq!(decode_role(18).unwrap(), PrincipalRole::Hr);
    assert_eq!(decode_role(encode_role(&PrincipalRole::Otk)).unwrap(), PrincipalRole::Otk);
}
