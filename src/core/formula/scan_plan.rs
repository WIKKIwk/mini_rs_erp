use crate::core::calculate_materials::{CalculateMaterial, normalize_key};
use crate::core::order_edit::material_identity_matches;

use super::{LayerAlternative, LayerInput};

#[derive(Debug, Clone, PartialEq)]
pub struct ScannedRollSpec {
    pub item_code: String,
    pub item_name: String,
    pub micron: Option<f64>,
}

/// Resolves scanned raw-material rolls against layers that have approved
/// alternatives and updates the planned option of each unambiguously matched
/// layer. Returns `Some(updated_layers)` only when at least one layer's
/// planned option changed.
pub fn select_planned_layers_from_scans(
    layers: &[LayerInput],
    scans: &[ScannedRollSpec],
    catalog: &[CalculateMaterial],
    is_print_stage: bool,
) -> Option<Vec<LayerInput>> {
    if scans.is_empty() || !layers.iter().any(LayerInput::has_alternatives) {
        return None;
    }
    let mut updated = layers.to_vec();
    let mut changed = false;

    for scan in scans {
        let mut layer_matches: Vec<(usize, LayerAlternative)> = Vec::new();
        for (layer_index, layer) in updated.iter().enumerate() {
            if !layer.has_alternatives() {
                continue;
            }
            let Some(primary) = layer.primary_option() else {
                continue;
            };
            let mut options = Vec::with_capacity(1 + layer.effective_alternatives().len());
            options.push(primary);
            for alt in layer.effective_alternatives() {
                if !options.iter().any(|existing| existing.matches_spec(&alt)) {
                    options.push(alt);
                }
            }
            let material_matches: Vec<LayerAlternative> = options
                .into_iter()
                .filter(|option| scan_matches_option_material(scan, option, catalog))
                .collect();
            if material_matches.is_empty() {
                continue;
            }
            let matched = match scan.micron.filter(|m| m.is_finite() && *m > 0.0) {
                Some(micron) => {
                    let exact: Vec<_> = material_matches
                        .into_iter()
                        .filter(|option| (micron - f64::from(option.micron)).abs() < 0.001)
                        .collect();
                    if exact.len() == 1 {
                        Some(exact.into_iter().next().unwrap())
                    } else {
                        None
                    }
                }
                None => {
                    if material_matches.len() == 1 {
                        Some(material_matches.into_iter().next().unwrap())
                    } else {
                        None
                    }
                }
            };
            if let Some(option) = matched {
                layer_matches.push((layer_index, option));
            }
        }

        let chosen = if layer_matches.len() == 1 {
            layer_matches.into_iter().next()
        } else if is_print_stage {
            layer_matches.into_iter().find(|(index, _)| *index == 0)
        } else {
            None
        };

        if let Some((index, option)) = chosen {
            let current = updated[index]
                .effective_planned()
                .or_else(|| updated[index].primary_option());
            if current.as_ref().is_none_or(|cur| !cur.matches_spec(&option)) {
                updated[index].set_planned_option(&option);
                updated[index].normalize_alternatives();
                changed = true;
            }
        }
    }

    changed.then_some(updated)
}

fn scan_matches_option_material(
    scan: &ScannedRollSpec,
    option: &LayerAlternative,
    catalog: &[CalculateMaterial],
) -> bool {
    let mut expected_names = Vec::with_capacity(3);
    if !option.material_id.trim().is_empty() {
        expected_names.push(option.material_id.trim());
    }
    if !option.material.trim().is_empty() {
        expected_names.push(option.material.trim());
    }
    let catalog_name = if !option.material_id.trim().is_empty() {
        catalog
            .iter()
            .find(|item| item.id.trim().eq_ignore_ascii_case(option.material_id.trim()))
            .map(|item| item.name.trim())
    } else {
        let key = normalize_key(&option.material);
        catalog
            .iter()
            .find(|item| normalize_key(&item.name) == key)
            .map(|item| item.name.trim())
    };
    if let Some(name) = catalog_name.filter(|name| !name.is_empty()) {
        expected_names.push(name);
    }

    let scan_identities = [scan.item_code.trim(), scan.item_name.trim()];
    scan_identities.iter().any(|identity| {
        !identity.is_empty()
            && expected_names
                .iter()
                .any(|expected| material_identity_matches(identity, expected))
    })
}
