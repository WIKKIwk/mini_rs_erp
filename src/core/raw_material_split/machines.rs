use super::guided::RezkaSetup;
use crate::core::preparation::PreparationError;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn legacy_pair_keeps_ids_and_new_machines_are_independent() {
        let mut setup: RezkaSetup = serde_json::from_value(json!({
            "large":{"max_width_mm":2600}, "small":{"max_width_mm":1400}
        }))
        .unwrap();
        setup.use_preparation_apparatus();
        let mut list = machines(&json!({"rezka_diameter_enabled":true}), &setup);
        assert_eq!(list[1].apparatus_id, RezkaSetup::SMALL_APPARATUS_ID);
        assert!(list[1].diameter_enabled);
        let mut next = list[1].clone();
        next.apparatus_id.clear();
        next.name = "Kichik rezka №2".into();
        next.max_width_mm = 1600;
        next.diameter_enabled = false;
        save_machine(&mut list, &mut setup, next).unwrap();
        assert_ne!(list[1].apparatus_id, list[2].apparatus_id);
        assert_eq!(setup.small.max_width_mm, 1600);
        let mut updated = list[2].clone();
        updated.active = false;
        save_machine(&mut list, &mut setup, updated.clone()).unwrap();
        assert_eq!(setup.small.max_width_mm, 1400);
        let mut first = list[1].clone();
        first.active = false;
        save_machine(&mut list, &mut setup, first).unwrap();
        let settings = json!({"rezka_machines":list});
        assert!(assigned(&settings, &setup, "small", None).is_none());
        assert!(assigned(&settings, &setup, "large", None).is_some());
        updated.apparatus_id = "foreign".into();
        assert!(save_machine(&mut list, &mut setup, updated).is_err());
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct Machine {
    #[serde(default)]
    pub apparatus_id: String,
    pub name: String,
    pub stage: String,
    pub max_width_mm: u32,
    pub diameter_enabled: bool,
    pub active: bool,
}

pub(crate) fn default_id(stage: &str) -> Option<&'static str> {
    match stage {
        "large" => Some(RezkaSetup::LARGE_APPARATUS_ID),
        "small" => Some(RezkaSetup::SMALL_APPARATUS_ID),
        _ => None,
    }
}

pub(crate) fn machines(settings: &Value, setup: &RezkaSetup) -> Vec<Machine> {
    if !settings["rezka_machines"].is_null() {
        return serde_json::from_value(settings["rezka_machines"].clone()).unwrap_or_default();
    }
    [
        ("large", "Katta", &setup.large),
        ("small", "Kichik", &setup.small),
    ]
    .into_iter()
    .map(|(stage, label, limits)| Machine {
        apparatus_id: limits.apparatus_id.clone(),
        stage: stage.into(),
        name: format!("{label} rezka №1"),
        max_width_mm: limits.max_width_mm,
        active: true,
        diameter_enabled: settings["rezka_diameter_enabled"] == true,
    })
    .collect()
}

pub(crate) fn assigned(
    settings: &Value,
    setup: &RezkaSetup,
    stage: &str,
    id: Option<&str>,
) -> Option<Machine> {
    let id = id.or_else(|| default_id(stage))?;
    machines(settings, setup)
        .into_iter()
        .find(|m| m.active && m.apparatus_id == id && m.stage == stage)
}

pub(crate) fn save_machine(
    list: &mut Vec<Machine>,
    setup: &mut RezkaSetup,
    mut next: Machine,
) -> Result<(), PreparationError> {
    next.name = next.name.trim().to_owned();
    let base = default_id(&next.stage).ok_or(PreparationError::Invalid("Rezka turini tanlang"))?;
    if next.name.is_empty()
        || next.name.chars().count() > 80
        || list.iter().any(|m| {
            m.apparatus_id != next.apparatus_id && m.name.to_lowercase() == next.name.to_lowercase()
        })
    {
        return Err(PreparationError::Invalid(
            "Apparat uchun takrorlanmaydigan nom kiriting",
        ));
    }
    if next.max_width_mm == 0
        || (next.stage == "small" && next.max_width_mm > RezkaSetup::SMALL_MAX_WIDTH_MM)
    {
        return Err(PreparationError::Invalid(
            "Kirish enini tekshiring. Kichik rezka uchun chegara 1600 mm.",
        ));
    }
    if next.apparatus_id.is_empty() {
        next.apparatus_id = format!("{base}:{:032x}", rand::random::<u128>());
        list.push(next);
    } else {
        let current = list
            .iter_mut()
            .find(|m| m.apparatus_id == next.apparatus_id && m.stage == next.stage)
            .ok_or(PreparationError::Invalid("Rezka apparati topilmadi"))?;
        *current = next;
    }
    // Keep a valid planning envelope while a whole stage is offline.
    // Only active machines can be assigned or receive work.
    let widest = |stage: &str| {
        list.iter()
            .filter(|m| m.stage == stage && m.active)
            .map(|m| m.max_width_mm)
            .max()
    };
    if let Some(width) = widest("large") {
        setup.large.max_width_mm = width;
    }
    if let Some(width) = widest("small") {
        setup.small.max_width_mm = width;
    }
    if !setup.valid()
        || list
            .iter()
            .any(|m| m.active && m.stage == "large" && m.max_width_mm <= setup.small.max_width_mm)
    {
        return Err(PreparationError::Invalid(
            "Katta rezkaning kirish eni kichik rezkanikidan katta bo‘lishi kerak",
        ));
    }
    Ok(())
}
