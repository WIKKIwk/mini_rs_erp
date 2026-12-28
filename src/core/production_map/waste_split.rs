use super::{ProductionMapError, apparatus, pechat};
use crate::core::apparatus_standard::RuntimeApparatusConfiguration;

/// Independent measurements. The legacy total has no known material breakdown.
#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct WasteSplit {
    pub clean_kg: f64,
    pub film_kg: f64,
}

impl WasteSplit {
    pub(crate) fn supports(machine: &RuntimeApparatusConfiguration) -> bool {
        pechat::is_pechat_apparatus(machine) || apparatus::is_lamination_apparatus(machine)
    }

    pub(crate) fn validate(
        self,
        machine: &RuntimeApparatusConfiguration,
        legacy: Option<f64>,
    ) -> Result<(), ProductionMapError> {
        if legacy.is_some()
            || !Self::supports(machine)
        {
            return Err(ProductionMapError::ProgressInputInvalid);
        }
        self.validate_amounts()
    }

    pub(crate) fn validate_amounts(self) -> Result<(), ProductionMapError> {
        if [self.clean_kg, self.film_kg].iter().any(|&kg| {
            kg < 0.0 || crate::core::quantity::normalize_erp_quantity(kg) != Some(kg)
        }) {
            return Err(ProductionMapError::ProgressInputInvalid);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::apparatus_standard::{
        ExecutionOperation, ProcessTechnology, test_support::{TestApparatusSpec, runtime_configuration},
    };

    #[test]
    fn waste_split_is_limited_to_print_and_lamination() {
        let id = "apparatus:default:asset-007";
        let mut machine = runtime_configuration(TestApparatusSpec::laminate(id, "Lamination"));
        let split = WasteSplit { clean_kg: 0.0, film_kg: 1.75 };
        assert!(split.validate(&machine, None).is_ok());
        assert!(split.validate(&machine, Some(1.75)).is_err());
        assert!(WasteSplit { clean_kg: -1.0, ..split }.validate(&machine, None).is_err());
        assert!(WasteSplit { clean_kg: 0.0000001, ..split }.validate(&machine, None).is_err());
        assert!(WasteSplit { clean_kg: 0.000001, ..split }.validate(&machine, None).is_ok());
        assert!(serde_json::from_str::<WasteSplit>(r#"{"film_kg":2}"#).is_err());
        machine.runtime.execution_profile.technology = ProcessTechnology::Flexographic;
        assert!(split.validate(&machine, None).is_err());
        machine.runtime.execution_profile.operation = ExecutionOperation::Glue;
        assert!(split.validate(&machine, None).is_err());
        let cut = runtime_configuration(TestApparatusSpec::cut(id, "Rezka"));
        assert!(split.validate(&cut, None).is_err());
    }
}
