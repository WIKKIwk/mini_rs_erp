use super::{SplitError, decimal_text, quantity};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RezkaMachine {
    #[serde(default)]
    pub apparatus_id: String,
    pub max_width_mm: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RezkaSetup {
    pub large: RezkaMachine,
    pub small: RezkaMachine,
}

impl RezkaSetup {
    pub(crate) const LARGE_APPARATUS_ID: &'static str = "preparation:rezka:large";
    pub(crate) const SMALL_APPARATUS_ID: &'static str = "preparation:rezka:small";
    pub(crate) const SMALL_MAX_WIDTH_MM: u32 = 1600;

    pub(crate) fn use_preparation_apparatus(&mut self) {
        self.large.apparatus_id = Self::LARGE_APPARATUS_ID.into();
        self.small.apparatus_id = Self::SMALL_APPARATUS_ID.into();
        self.small.max_width_mm = self.small.max_width_mm.min(Self::SMALL_MAX_WIDTH_MM);
    }

    pub fn valid(&self) -> bool {
        [&self.large, &self.small]
            .iter()
            .all(|machine| !machine.apparatus_id.trim().is_empty() && machine.max_width_mm > 0)
            && self.large.apparatus_id != self.small.apparatus_id
            && self.large.max_width_mm > self.small.max_width_mm
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct RezkaLane {
    pub order_id: String,
    pub code: String,
    pub width_mm: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct GuidedRoll {
    pub setup: RezkaSetup,
    pub lanes: Vec<RezkaLane>,
    pub max_trim_mm: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct GuidedOutput<'a> {
    pub width_mm: String,
    pub order_id: Option<&'a str>,
    pub lanes: &'a [RezkaLane],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CutMode {
    Halves,
    Direct,
    Small,
}

impl CutMode {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Halves => "halves",
            Self::Direct => "direct",
            Self::Small => "small",
        }
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct GuidedCut<'a> {
    pub apparatus_id: &'a str,
    pub mode: CutMode,
    pub stage: &'static str,
    pub cut_positions_mm: Vec<String>,
    pub trim_mm: String,
    pub outputs: Vec<GuidedOutput<'a>>,
}

impl GuidedRoll {
    pub fn cut(&self, raw_width: &str) -> Result<Option<GuidedCut<'_>>, SplitError> {
        self.plan(raw_width, false)
    }

    pub(crate) fn direct(&self, raw_width: &str) -> Result<Option<GuidedCut<'_>>, SplitError> {
        self.plan(raw_width, true)
    }

    fn plan(&self, raw_width: &str, direct: bool) -> Result<Option<GuidedCut<'_>>, SplitError> {
        const MM: i64 = 1_000_000;
        let max_small = i64::from(self.setup.small.max_width_mm) * MM;
        let max_large = i64::from(self.setup.large.max_width_mm) * MM;
        let raw_width = quantity(raw_width, false)?;
        if !self.setup.valid() || self.lanes.is_empty() || self.lanes.len() > 100 {
            return Err(SplitError::Invalid("Rezka bichimini tekshiring"));
        }
        let mut edges = Vec::with_capacity(self.lanes.len());
        let mut usable: i64 = 0;
        for lane in &self.lanes {
            usable = usable
                .checked_add(quantity(&lane.width_mm, false)?)
                .ok_or(SplitError::Invalid("Kadrlarning jami eni noto‘g‘ri"))?;
            edges.push(usable);
        }
        if raw_width < usable || raw_width - usable > quantity(&self.max_trim_mm, true)? {
            return Err(SplitError::Invalid(
                "O‘lchangan rulon eni tasdiqlangan bichimga mos emas",
            ));
        }
        if self.lanes.len() == 1 {
            return Ok(None);
        }
        if raw_width > max_large {
            return Err(SplitError::Invalid("Rulon Katta Rezkaning kirish enidan oshadi"));
        }
        let all = || (1..=edges.len()).collect::<Vec<_>>();
        let (mode, machine, stage, ends) = if !direct && raw_width <= max_small {
            (CutMode::Small, &self.setup.small, "small", all())
        } else {
            let middle = edges[..edges.len() - 1]
                .iter()
                .copied()
                .enumerate()
                .filter(|&(_, left)| left <= max_small && usable - left <= max_small)
                .min_by_key(|&(_, left)| (left - (usable - left)).abs());
            // Two single lanes already constitute the final cut. A legal
            // direct cut is also possible when no intermediate pair fits.
            if !direct && edges.len() > 2 && let Some((index, _)) = middle {
                (CutMode::Halves, &self.setup.large, "large", vec![index + 1, edges.len()])
            } else {
                (CutMode::Direct, &self.setup.large, "large", all())
            }
        };
        let mut start = 0;
        let mut position = 0;
        let mut outputs = Vec::with_capacity(ends.len());
        for &end in &ends {
            let lanes = &self.lanes[start..end];
            let edge = edges[end - 1];
            outputs.push(GuidedOutput {
                width_mm: decimal_text(edge - position),
                order_id: (lanes.len() == 1).then(|| lanes[0].order_id.as_str()),
                lanes,
            });
            start = end;
            position = edge;
        }
        Ok(Some(GuidedCut {
            mode,
            apparatus_id: &machine.apparatus_id,
            stage,
            cut_positions_mm: ends[..ends.len() - 1]
                .iter()
                .map(|&end| decimal_text(edges[end - 1]))
                .collect(),
            trim_mm: decimal_text(raw_width - usable),
            outputs,
        }))
    }

    pub fn child(&self, lanes: &[RezkaLane]) -> Self {
        Self {
            setup: self.setup.clone(),
            lanes: lanes.to_vec(),
            max_trim_mm: "0".into(),
        }
    }
}
