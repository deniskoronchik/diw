use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepStatus {
    Todo,
    Done,
}

impl StepStatus {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "todo" => Ok(Self::Todo),
            "done" => Ok(Self::Done),
            _ => Err("Step status must be todo or done".into()),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::Done => "done",
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub title: String,
    pub status: StepStatus,
}

impl Step {
    pub fn validate(&self) -> Result<(), String> {
        if self.title.trim().is_empty() || self.title.contains(['\n', '\r']) {
            return Err("Provide a non-empty step title on one line.".into());
        }
        Ok(())
    }
}

#[derive(Serialize)]
pub struct StepProgress {
    pub done: usize,
    pub total: usize,
    pub percent: usize,
}

impl std::fmt::Display for StepProgress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{} steps ({}%)", self.done, self.total, self.percent)
    }
}

impl StepProgress {
    pub fn from_steps(steps: &[Step]) -> Option<Self> {
        let total = steps.len();
        if total == 0 {
            return None;
        }
        let done = steps
            .iter()
            .filter(|step| step.status == StepStatus::Done)
            .count();
        Some(Self {
            done,
            total,
            percent: 100 * done / total,
        })
    }
}
