//! Runtime estimates use measured lengths within each layer. Approved order variants stay independent.
use super::{DEFAULT_ADHESIVE_GSM_PER_BOND, LayerAlternative, LayerInput};
use super::{calculation::production_lengths, materials::gsm_cell_with_catalog};
use crate::core::calculate_materials::CalculateMaterial;
use serde::Serialize;

pub(crate) fn roll_gsm(spec: &LayerAlternative, catalog: &[CalculateMaterial]) -> Option<f64> {
    gsm_cell_with_catalog(
        &spec.material,
        &spec.material_id,
        &spec.micron.to_string(),
        spec.micron,
        catalog,
    )
    .ok()
    .filter(|gsm| gsm.is_finite() && *gsm > 0.0)
}

pub(crate) fn film_kg(width_mm: f64, length_m: f64, gsm: f64) -> f64 {
    width_mm * length_m * gsm / 1_000_000.0
}

pub(crate) struct Span<'a> {
    pub layer: i32,
    pub material: &'a str,
    pub micron: i32,
    pub used_mm: i64,
    pub gsm: Option<f64>,
}

#[derive(Serialize)]
pub(crate) struct MixEstimate {
    pub net_order_m: f64,
    pub production_order_m: f64,
    pub kg_per_1000_m: f64,
    pub input_roll: Option<InputRollEstimate>,
}

#[derive(Serialize)]
pub(crate) struct InputRollEstimate {
    pub meters: f64,
    pub layers_kg: Vec<f64>,
    pub adhesive_kg: f64,
    pub total_kg: f64,
}

pub(crate) fn estimate(
    layers: &[LayerInput],
    spans: &[Span<'_>],
    catalog: &[CalculateMaterial],
    width_mm: f64,
    order_kg: f64,
    waste_percent: f64,
    input_m: Option<f64>,
) -> Option<MixEstimate> {
    if !width_mm.is_finite()
        || width_mm <= 0.0
        || !order_kg.is_finite()
        || order_kg <= 0.0
        || !(0.0..100.0).contains(&waste_percent)
        || spans.is_empty()
        || layers.is_empty()
        || spans
            .iter()
            .any(|s| s.layer < 1 || s.layer as usize > layers.len())
    {
        return None;
    }
    let mut mixed = false;
    let mut layer_gsm = Vec::with_capacity(layers.len());
    for (index, layer) in layers.iter().enumerate() {
        let mut mm = 0.0;
        let mut weighted = 0.0;
        let mut first = None;
        for s in spans
            .iter()
            .filter(|s| s.layer as usize == index + 1 && s.used_mm > 0)
        {
            let spec = (s.material, s.micron);
            mixed |= *first.get_or_insert(spec) != spec;
            let gsm = s.gsm.filter(|g| g.is_finite() && *g > 0.0)?;
            mm += s.used_mm as f64;
            weighted += s.used_mm as f64 * gsm;
        }
        let gsm = if mm > 0.0 {
            weighted / mm
        } else {
            let planned = layer
                .effective_planned()
                .or_else(|| layer.primary_option())?;
            roll_gsm(&planned, catalog)?
        };
        layer_gsm.push(gsm);
    }
    if !mixed {
        return None;
    }
    let adhesive = (layers.len() - 1) as f64 * DEFAULT_ADHESIVE_GSM_PER_BOND;
    let total = adhesive + layer_gsm.iter().sum::<f64>();
    let (net_order_m, _, production_order_m) =
        production_lengths(order_kg, width_mm, total, waste_percent);
    let kg_per_1000_m = film_kg(width_mm, 1000.0, total);
    if !production_order_m.is_finite() || !kg_per_1000_m.is_finite() || kg_per_1000_m <= 0.0 {
        return None;
    }
    let input_roll =
        input_m
            .filter(|m| m.is_finite() && *m > 0.0)
            .map(|meters| InputRollEstimate {
                meters,
                layers_kg: layer_gsm
                    .iter()
                    .map(|gsm| film_kg(width_mm, meters, *gsm))
                    .collect(),
                adhesive_kg: film_kg(width_mm, meters, adhesive),
                total_kg: film_kg(width_mm, meters, total),
            });
    Some(MixEstimate {
        net_order_m,
        production_order_m,
        kg_per_1000_m,
        input_roll,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::calculate_materials::default_calculate_materials;

    #[test]
    fn runtime_mix_weights_each_layer_by_its_own_measured_length() {
        let layers = [LayerInput::new("PET", "12"), LayerInput::new("OPP", "20")];
        let mut spans = [
            Span {
                layer: 1,
                material: "PET",
                micron: 12,
                used_mm: 6000,
                gsm: Some(16.8),
            },
            Span {
                layer: 1,
                material: "PET",
                micron: 18,
                used_mm: 4000,
                gsm: Some(25.2),
            },
            Span {
                layer: 2,
                material: "OPP",
                micron: 20,
                used_mm: 1000,
                gsm: Some(18.1),
            },
            Span {
                layer: 2,
                material: "PE",
                micron: 40,
                used_mm: 1000,
                gsm: Some(36.8),
            },
        ];
        let calc = |segments: &[Span<'_>]| {
            estimate(
                &layers,
                segments,
                &default_calculate_materials(),
                800.0,
                100.0,
                5.0,
                Some(2.0),
            )
        };
        let weight = calc(&spans).unwrap();
        let expected = (20.16 + 27.45 + 2.5) * 0.8;
        assert!((weight.kg_per_1000_m - expected).abs() < 1e-9);
        assert!((weight.input_roll.unwrap().total_kg - expected * 0.002).abs() < 1e-9);
        assert_eq!(weight.production_order_m, 3000.0);
        spans.reverse();
        assert!((calc(&spans).unwrap().kg_per_1000_m - expected).abs() < 1e-9);
        spans[0].gsm = None;
        assert!(calc(&spans).is_none()); // legacy observation without a historical GSM
        assert!(calc(&spans[2..3]).is_none()); // a single specification is not a mix
    }

    #[test]
    fn runtime_mix_uses_catalog_gsm_and_keeps_unobserved_layers_on_their_plan() {
        let mut catalog = default_calculate_materials();
        let pet = catalog.iter_mut().find(|m| m.id == "builtin-pet").unwrap();
        pet.variants
            .iter_mut()
            .find(|v| v.micron == 12)
            .unwrap()
            .actual_gsm = Some(17.3);
        let roll = LayerAlternative::with_material_id("builtin-pet", "PET", 12);
        assert_eq!(roll_gsm(&roll, &catalog), Some(17.3));
        let mut second = LayerInput::new("OPP", "20");
        second.planned_alternative = Some(LayerAlternative::new("PET", 12));
        let layers = [LayerInput::new("PET", "12"), second];
        let mut spans = [
            Span {
                layer: 1,
                material: "PET",
                micron: 12,
                used_mm: 6000,
                gsm: Some(17.3),
            },
            Span {
                layer: 1,
                material: "OPP",
                micron: 12,
                used_mm: 4000,
                gsm: Some(10.86),
            },
        ];
        let calc = |ss: &[Span<'_>]| estimate(&layers, ss, &catalog, 1000.0, 300.0, 0.0, None);
        let mixed = calc(&spans).unwrap();
        assert!((mixed.kg_per_1000_m - (17.3 * 0.6 + 10.86 * 0.4 + 17.3 + 2.5)).abs() < 1e-9);
        assert!(mixed.input_roll.is_none());
        spans[1].used_mm = 0;
        assert!(calc(&spans).is_none());
    }
}
