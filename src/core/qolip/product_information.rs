use std::collections::HashMap;

use bytes::Bytes;
use serde::Serialize;

use super::{QolipError, QolipService, QolipStorageError};
use crate::core::auth::models::Principal;

pub const MAX_DETAILS_CHARS: usize = 4000;
pub const MAX_ATTACHMENT_BYTES: usize = 20 * 1024 * 1024;

#[derive(Clone, Copy)]
pub enum InformationTarget<'a> {
    Product(&'a str),
    Paddon(PaddonInformationTarget<'a>),
}

#[derive(Clone, Copy)]
pub enum PaddonInformationTarget<'a> {
    Current(&'a str),
    ArchiveEntry(&'a str),
}

#[derive(Clone, Copy, Default, Serialize)]
pub struct ProductInformationStatus {
    pub revision: i64,
    pub has_content: bool,
}

#[derive(Default, Serialize)]
pub struct ProductInformation {
    pub revision: i64,
    pub details: String,
    pub attachment_name: Option<String>,
    pub attachment_size: Option<i32>,
}

pub struct ProductAttachment {
    pub name: String,
    pub content: Bytes,
}

pub enum AttachmentEdit {
    Keep,
    Remove,
    Replace(ProductAttachment),
}

pub struct ProductInformationEdit {
    pub revision: i64,
    pub details: String,
    pub attachment: AttachmentEdit,
}

impl QolipService {
    pub async fn product_information_statuses(
        &self,
        codes: &[String],
    ) -> Result<HashMap<String, ProductInformationStatus>, QolipError> {
        self.store.product_information_statuses(codes).await
    }

    pub async fn information(
        &self,
        target: InformationTarget<'_>,
    ) -> Result<ProductInformation, QolipError> {
        self.store.information(target).await
    }

    pub async fn save_information(
        &self,
        target: InformationTarget<'_>,
        edit: ProductInformationEdit,
        principal: &Principal,
    ) -> Result<Option<ProductInformation>, QolipError> {
        self.store.save_information(target, edit, principal).await
    }

    pub async fn information_attachment(
        &self,
        target: InformationTarget<'_>,
        revision: i64,
    ) -> Result<Option<ProductAttachment>, QolipError> {
        self.store.information_attachment(target, revision).await
    }

    pub async fn ensure_paddon_information_access(
        &self,
        target: PaddonInformationTarget<'_>,
        principal: &Principal,
        admin: bool,
    ) -> Result<(), QolipStorageError> {
        let allowed = if admin {
            None
        } else {
            Some(self.warehouses_for_principal(principal, false).await?)
        };
        self.store
            .ensure_paddon_information_access(target, allowed.as_deref())
            .await
    }
}
