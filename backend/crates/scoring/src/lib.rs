use heuristics::Flag;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Clean,
    MildSus,
    Sketchy,
    HighRisk,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ScoreReport {
    pub vibe_score: u8,
    pub verdict: Verdict,
}

pub fn score(flags: &[Flag]) -> u8 {
    let deduction = flags
        .iter()
        .map(|flag| flag.severity as u16)
        .sum::<u16>()
        .min(100);

    (100 - deduction) as u8
}

pub fn verdict(vibe_score: u8) -> Verdict {
    match vibe_score {
        90..=100 => Verdict::Clean,
        70..=89 => Verdict::MildSus,
        40..=69 => Verdict::Sketchy,
        _ => Verdict::HighRisk,
    }
}

pub fn summarize(flags: &[Flag]) -> ScoreReport {
    let vibe_score = score(flags);
    ScoreReport {
        vibe_score,
        verdict: verdict(vibe_score),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use heuristics::Flag;

    #[test]
    fn score_caps_at_zero() {
        let flags = vec![Flag::new("a", 80, "x"), Flag::new("b", 80, "y")];
        assert_eq!(score(&flags), 0);
    }

    #[test]
    fn verdict_tracks_score_ranges() {
        assert_eq!(verdict(100), Verdict::Clean);
        assert_eq!(verdict(75), Verdict::MildSus);
        assert_eq!(verdict(50), Verdict::Sketchy);
        assert_eq!(verdict(10), Verdict::HighRisk);
    }
}
