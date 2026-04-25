use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt;
use std::str::FromStr;

pub const SHARP_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
pub const FLAT_NAMES: [&str; 12] = [
    "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
];

const MAJOR_SCALE: [i8; 7] = [0, 2, 4, 5, 7, 9, 11];
const NATURAL_MINOR_SCALE: [i8; 7] = [0, 2, 3, 5, 7, 8, 10];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Major,
    Minor,
}

impl FromStr for Mode {
    type Err = TonalError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "major" | "maj" | "ionian" => Ok(Self::Major),
            "minor" | "min" | "aeolian" => Ok(Self::Minor),
            other => Err(TonalError::InvalidMode(other.to_string())),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PitchClass(pub u8);

impl PitchClass {
    pub fn new(value: i16) -> Self {
        Self(value.rem_euclid(12) as u8)
    }

    pub fn transpose(self, semitones: i16) -> Self {
        Self::new(self.0 as i16 + semitones)
    }

    pub fn name(self, prefer_flats: bool) -> &'static str {
        if prefer_flats {
            FLAT_NAMES[self.0 as usize]
        } else {
            SHARP_NAMES[self.0 as usize]
        }
    }
}

impl FromStr for PitchClass {
    type Err = TonalError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let text = s.trim();
        if text.is_empty() {
            return Err(TonalError::InvalidPitch(s.to_string()));
        }
        let mut chars = text.chars();
        let letter = chars.next().unwrap().to_ascii_uppercase();
        let base = match letter {
            'C' => 0,
            'D' => 2,
            'E' => 4,
            'F' => 5,
            'G' => 7,
            'A' => 9,
            'B' => 11,
            _ => return Err(TonalError::InvalidPitch(s.to_string())),
        };
        let mut offset = 0;
        for accidental in chars {
            match accidental {
                '#' | '♯' => offset += 1,
                'b' | '♭' => offset -= 1,
                _ => return Err(TonalError::InvalidPitch(s.to_string())),
            }
        }
        Ok(Self::new(base + offset))
    }
}

impl fmt::Display for PitchClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name(false))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChordQuality {
    Major,
    Minor,
    Diminished,
    Augmented,
    Dominant7,
    Major7,
    Minor7,
    HalfDiminished7,
    Diminished7,
    Suspended,
    Power,
    Unknown,
}

impl ChordQuality {
    pub fn is_major_family(&self) -> bool {
        matches!(
            self,
            Self::Major | Self::Dominant7 | Self::Major7 | Self::Suspended | Self::Power
        )
    }

    pub fn is_minor_family(&self) -> bool {
        matches!(self, Self::Minor | Self::Minor7)
    }

    pub fn suffix(&self) -> &'static str {
        match self {
            Self::Major => "",
            Self::Minor => "m",
            Self::Diminished => "dim",
            Self::Augmented => "aug",
            Self::Dominant7 => "7",
            Self::Major7 => "maj7",
            Self::Minor7 => "m7",
            Self::HalfDiminished7 => "m7b5",
            Self::Diminished7 => "dim7",
            Self::Suspended => "sus",
            Self::Power => "5",
            Self::Unknown => "",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chord {
    pub root: PitchClass,
    pub quality: ChordQuality,
    pub symbol: String,
}

impl Chord {
    pub fn parse(input: &str) -> Result<Self, TonalError> {
        let symbol = input.trim().replace('♭', "b").replace('♯', "#");
        if symbol.is_empty() {
            return Err(TonalError::InvalidChord(input.to_string()));
        }
        let chars: Vec<char> = symbol.chars().collect();
        let mut root_len = 1;
        if chars.len() >= 2 && (chars[1] == '#' || chars[1] == 'b') {
            root_len = 2;
        }
        let root_text: String = chars[..root_len].iter().collect();
        let root = PitchClass::from_str(&root_text)?;
        let suffix = symbol[root_len..]
            .trim()
            .trim_start_matches(':')
            .to_ascii_lowercase();
        let quality = if suffix.is_empty() || suffix == "maj" || suffix == "m3" {
            ChordQuality::Major
        } else if suffix == "m" || suffix == "min" || suffix == "-" {
            ChordQuality::Minor
        } else if suffix == "7" || suffix == "dom7" {
            ChordQuality::Dominant7
        } else if suffix == "maj7" || suffix == "ma7" || suffix == "m7+" || suffix == "△7" {
            ChordQuality::Major7
        } else if suffix == "m7" || suffix == "min7" || suffix == "-7" {
            ChordQuality::Minor7
        } else if suffix == "dim" || suffix == "o" || suffix == "°" {
            ChordQuality::Diminished
        } else if suffix == "dim7" || suffix == "o7" || suffix == "°7" {
            ChordQuality::Diminished7
        } else if suffix == "m7b5" || suffix == "ø" || suffix == "ø7" || suffix == "half-dim" {
            ChordQuality::HalfDiminished7
        } else if suffix == "aug" || suffix == "+" {
            ChordQuality::Augmented
        } else if suffix.starts_with("sus") {
            ChordQuality::Suspended
        } else if suffix == "5" {
            ChordQuality::Power
        } else {
            ChordQuality::Unknown
        };
        Ok(Self {
            root,
            quality,
            symbol,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Key {
    pub tonic: PitchClass,
    pub mode: Mode,
}

impl Key {
    pub fn parse(input: &str) -> Result<Self, TonalError> {
        let cleaned = input.trim().replace('♭', "b").replace('♯', "#");
        if cleaned.is_empty() {
            return Err(TonalError::InvalidKey(input.to_string()));
        }
        let parts: Vec<&str> = cleaned.split_whitespace().collect();
        if parts.len() == 1 {
            let lower = parts[0].to_ascii_lowercase();
            if lower.ends_with('m') && lower.len() > 1 && !lower.ends_with("dim") {
                let root = &parts[0][..parts[0].len() - 1];
                return Ok(Self {
                    tonic: PitchClass::from_str(root)?,
                    mode: Mode::Minor,
                });
            }
            Ok(Self {
                tonic: PitchClass::from_str(parts[0])?,
                mode: Mode::Major,
            })
        } else {
            Ok(Self {
                tonic: PitchClass::from_str(parts[0])?,
                mode: Mode::from_str(parts[1])?,
            })
        }
    }

    pub fn scale(&self) -> [PitchClass; 7] {
        let template = match self.mode {
            Mode::Major => MAJOR_SCALE,
            Mode::Minor => NATURAL_MINOR_SCALE,
        };
        template.map(|i| self.tonic.transpose(i as i16))
    }

    pub fn prefer_flats(&self) -> bool {
        matches!(self.tonic.0, 3 | 5 | 8 | 10 | 1 | 6)
    }

    pub fn name(&self) -> String {
        let base = self.tonic.name(self.prefer_flats());
        match self.mode {
            Mode::Major => base.to_string(),
            Mode::Minor => format!("{} minor", base),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiatonicChord {
    pub degree: u8,
    pub symbol: String,
    pub roman: String,
    pub function: HarmonicFunction,
    pub root: String,
    pub quality: ChordQuality,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HarmonicFunction {
    Tonic,
    Subdominant,
    Dominant,
    Secondary,
    Borrowed,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChordAnalysis {
    pub input: String,
    pub normalized: String,
    pub roman: String,
    pub function: HarmonicFunction,
    pub degree: Option<u8>,
    pub quality: ChordQuality,
    pub diatonic: bool,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressionAnalysis {
    pub key: String,
    pub chords: Vec<ChordAnalysis>,
    pub cadences: Vec<Cadence>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Cadence {
    pub cadence_type: String,
    pub at: usize,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CircleNode {
    pub index: u8,
    pub major: String,
    pub relative_minor: String,
    pub pitch_class: u8,
    pub neighbors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CircleMap {
    pub nodes: Vec<CircleNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transposition {
    pub from_key: String,
    pub to_key: String,
    pub semitones: i8,
    pub original: Vec<String>,
    pub transposed: Vec<String>,
    pub roman: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Exercise {
    pub exercise_type: String,
    pub prompt: String,
    pub key: String,
    pub progression: Vec<String>,
    pub answer: Vec<String>,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradeResult {
    pub correct: bool,
    pub score: u8,
    pub expected: Vec<String>,
    pub received: Vec<String>,
    pub feedback: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzeRequest {
    pub key: String,
    pub progression: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransposeRequest {
    pub from_key: String,
    pub to_key: String,
    pub progression: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExerciseRequest {
    pub exercise_type: Option<String>,
    pub key: Option<String>,
    pub seed: Option<u64>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradeRequest {
    pub exercise_type: String,
    pub key: String,
    pub progression: Vec<String>,
    pub answer: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TonalError {
    InvalidPitch(String),
    InvalidChord(String),
    InvalidKey(String),
    InvalidMode(String),
    EmptyProgression,
}

impl fmt::Display for TonalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPitch(s) => write!(f, "invalid pitch class: {s}"),
            Self::InvalidChord(s) => write!(f, "invalid chord: {s}"),
            Self::InvalidKey(s) => write!(f, "invalid key: {s}"),
            Self::InvalidMode(s) => write!(f, "invalid mode: {s}"),
            Self::EmptyProgression => write!(f, "progression must include at least one chord"),
        }
    }
}

impl std::error::Error for TonalError {}

pub fn circle_of_fifths() -> CircleMap {
    let majors = [
        "C", "G", "D", "A", "E", "B", "F#", "Db", "Ab", "Eb", "Bb", "F",
    ];
    let nodes = majors
        .iter()
        .enumerate()
        .map(|(index, major)| {
            let major_pc = PitchClass::from_str(major).unwrap();
            let rel_minor = major_pc.transpose(-3);
            let prev = majors[(index + 11) % 12].to_string();
            let next = majors[(index + 1) % 12].to_string();
            CircleNode {
                index: index as u8,
                major: major.to_string(),
                relative_minor: format!(
                    "{}m",
                    rel_minor.name(matches!(rel_minor.0, 1 | 3 | 6 | 8 | 10))
                ),
                pitch_class: major_pc.0,
                neighbors: vec![prev, next],
            }
        })
        .collect();
    CircleMap { nodes }
}

pub fn diatonic_triads(key: &Key) -> Vec<DiatonicChord> {
    let scale = key.scale();
    (0..7)
        .map(|idx| {
            let degree = idx + 1;
            let quality = triad_quality_for_degree(key.mode, degree as u8);
            let roman = roman_for(degree as u8, &quality, true, key.mode);
            let function = function_for_degree(degree as u8);
            let root = scale[idx].name(key.prefer_flats()).to_string();
            DiatonicChord {
                degree: degree as u8,
                symbol: format!("{}{}", root, quality.suffix()),
                roman,
                function,
                root,
                quality,
            }
        })
        .collect()
}

fn triad_quality_for_degree(mode: Mode, degree: u8) -> ChordQuality {
    match mode {
        Mode::Major => match degree {
            1 | 4 | 5 => ChordQuality::Major,
            2 | 3 | 6 => ChordQuality::Minor,
            7 => ChordQuality::Diminished,
            _ => ChordQuality::Unknown,
        },
        Mode::Minor => match degree {
            1 | 4 | 5 => ChordQuality::Minor,
            3 | 6 | 7 => ChordQuality::Major,
            2 => ChordQuality::Diminished,
            _ => ChordQuality::Unknown,
        },
    }
}

fn roman_for(degree: u8, quality: &ChordQuality, diatonic: bool, mode: Mode) -> String {
    let base_upper = ["", "I", "II", "III", "IV", "V", "VI", "VII"];
    let majorish = quality.is_major_family() || matches!(quality, ChordQuality::Augmented);
    let mut roman = if majorish {
        base_upper[degree as usize].to_string()
    } else {
        base_upper[degree as usize].to_ascii_lowercase()
    };
    if matches!(
        quality,
        ChordQuality::Diminished | ChordQuality::HalfDiminished7 | ChordQuality::Diminished7
    ) {
        roman = roman.to_ascii_lowercase();
        roman.push('°');
    } else if matches!(quality, ChordQuality::Augmented) {
        roman.push('+');
    }
    if matches!(
        quality,
        ChordQuality::Dominant7
            | ChordQuality::Major7
            | ChordQuality::Minor7
            | ChordQuality::HalfDiminished7
            | ChordQuality::Diminished7
    ) {
        roman.push('7');
    }
    if !diatonic && mode == Mode::Major && degree == 6 && quality.is_major_family() {
        return "♭VI".to_string();
    }
    roman
}

fn function_for_degree(degree: u8) -> HarmonicFunction {
    match degree {
        1 | 3 | 6 => HarmonicFunction::Tonic,
        2 | 4 => HarmonicFunction::Subdominant,
        5 | 7 => HarmonicFunction::Dominant,
        _ => HarmonicFunction::Unknown,
    }
}

pub fn analyze_progression(
    key_text: &str,
    progression: &[String],
) -> Result<ProgressionAnalysis, TonalError> {
    if progression.is_empty() {
        return Err(TonalError::EmptyProgression);
    }
    let key = Key::parse(key_text)?;
    let chords: Result<Vec<_>, _> = progression.iter().map(|s| analyze_chord(&key, s)).collect();
    let chords = chords?;
    let cadences = detect_cadences(&chords);
    Ok(ProgressionAnalysis {
        key: key.name(),
        chords,
        cadences,
    })
}

pub fn analyze_chord(key: &Key, chord_text: &str) -> Result<ChordAnalysis, TonalError> {
    let chord = Chord::parse(chord_text)?;
    let scale = key.scale();
    if let Some(idx) = scale.iter().position(|pc| *pc == chord.root) {
        let degree = (idx + 1) as u8;
        let expected = triad_quality_for_degree(key.mode, degree);
        let diatonic = quality_compatible(&chord.quality, &expected);
        let function = if diatonic {
            function_for_degree(degree)
        } else if is_secondary_dominant(key, &chord) {
            HarmonicFunction::Secondary
        } else {
            HarmonicFunction::Borrowed
        };
        let roman = if function == HarmonicFunction::Secondary {
            secondary_roman(key, &chord)
                .unwrap_or_else(|| roman_for(degree, &chord.quality, false, key.mode))
        } else {
            roman_for(degree, &chord.quality, diatonic, key.mode)
        };
        let explanation = explain(&roman, &function, diatonic);
        return Ok(ChordAnalysis {
            input: chord_text.to_string(),
            normalized: format!(
                "{}{}",
                chord.root.name(key.prefer_flats()),
                chord.quality.suffix()
            ),
            roman,
            function,
            degree: Some(degree),
            quality: chord.quality,
            diatonic,
            explanation,
        });
    }
    if let Some(roman) = secondary_roman(key, &chord) {
        return Ok(ChordAnalysis {
            input: chord_text.to_string(),
            normalized: format!(
                "{}{}",
                chord.root.name(key.prefer_flats()),
                chord.quality.suffix()
            ),
            roman,
            function: HarmonicFunction::Secondary,
            degree: None,
            quality: chord.quality,
            diatonic: false,
            explanation: "secondary dominant: a temporary dominant pointing at a diatonic target"
                .to_string(),
        });
    }
    let borrowed = borrowed_degree(key, chord.root);
    let is_borrowed = borrowed.is_some();
    Ok(ChordAnalysis {
        input: chord_text.to_string(),
        normalized: format!(
            "{}{}",
            chord.root.name(key.prefer_flats()),
            chord.quality.suffix()
        ),
        roman: borrowed.unwrap_or_else(|| "?".to_string()),
        function: if is_borrowed {
            HarmonicFunction::Borrowed
        } else {
            HarmonicFunction::Unknown
        },
        degree: None,
        quality: chord.quality,
        diatonic: false,
        explanation: if is_borrowed {
            "borrowed/modal mixture color outside the home scale"
        } else {
            "outside the implemented rule set"
        }
        .to_string(),
    })
}

fn quality_compatible(actual: &ChordQuality, expected: &ChordQuality) -> bool {
    actual == expected
        || (expected == &ChordQuality::Major
            && matches!(
                actual,
                ChordQuality::Major7
                    | ChordQuality::Dominant7
                    | ChordQuality::Suspended
                    | ChordQuality::Power
            ))
        || (expected == &ChordQuality::Minor && matches!(actual, ChordQuality::Minor7))
        || (expected == &ChordQuality::Diminished
            && matches!(
                actual,
                ChordQuality::HalfDiminished7 | ChordQuality::Diminished7
            ))
}

fn is_secondary_dominant(key: &Key, chord: &Chord) -> bool {
    secondary_roman(key, chord).is_some()
}

fn secondary_roman(key: &Key, chord: &Chord) -> Option<String> {
    if !matches!(chord.quality, ChordQuality::Major | ChordQuality::Dominant7) {
        return None;
    }
    let scale = key.scale();
    for (idx, target) in scale.iter().enumerate() {
        // Dominant root resolves down a perfect fifth / up a perfect fourth to its target.
        if chord.root.transpose(5) == *target && idx != 0 {
            let target_degree = (idx + 1) as u8;
            let mut rn = "V".to_string();
            if chord.quality == ChordQuality::Dominant7 {
                rn.push('7');
            }
            rn.push('/');
            rn.push_str(
                &roman_for(
                    target_degree,
                    &triad_quality_for_degree(key.mode, target_degree),
                    true,
                    key.mode,
                )
                .replace('°', ""),
            );
            return Some(rn);
        }
    }
    None
}

fn borrowed_degree(key: &Key, root: PitchClass) -> Option<String> {
    if key.mode == Mode::Major {
        let flat_six = key.tonic.transpose(8);
        let flat_seven = key.tonic.transpose(10);
        let flat_three = key.tonic.transpose(3);
        let minor_four = key.tonic.transpose(5);
        if root == flat_six {
            return Some("♭VI".to_string());
        }
        if root == flat_seven {
            return Some("♭VII".to_string());
        }
        if root == flat_three {
            return Some("♭III".to_string());
        }
        if root == minor_four {
            return Some("iv".to_string());
        }
    }
    None
}

fn explain(roman: &str, function: &HarmonicFunction, diatonic: bool) -> String {
    let role = match function {
        HarmonicFunction::Tonic => "home/resting stability",
        HarmonicFunction::Subdominant => "departure and preparation",
        HarmonicFunction::Dominant => "tension pulling toward tonic",
        HarmonicFunction::Secondary => "temporary dominantization",
        HarmonicFunction::Borrowed => "modal mixture color",
        HarmonicFunction::Unknown => "not recognized",
    };
    format!(
        "{roman} is {role}{}",
        if diatonic {
            " inside the key"
        } else {
            " outside the basic diatonic set"
        }
    )
}

pub fn detect_cadences(chords: &[ChordAnalysis]) -> Vec<Cadence> {
    let mut out = Vec::new();
    for i in 1..chords.len() {
        let prev = chords[i - 1].roman.as_str();
        let curr = chords[i].roman.as_str();
        let ctype = if (prev.starts_with('V') || prev.starts_with("vii"))
            && curr.eq_ignore_ascii_case("I")
        {
            Some((
                "authentic",
                "strong V→I resolution: period at the end of a sentence",
            ))
        } else if prev.eq_ignore_ascii_case("IV") && curr.eq_ignore_ascii_case("I") {
            Some(("plagal", "gentle IV→I Amen resolution"))
        } else if prev.starts_with('V') && curr.eq_ignore_ascii_case("vi") {
            Some(("deceptive", "V→vi plot twist: expected home is delayed"))
        } else if matches!(prev, "ii" | "ii7" | "IV" | "iv")
            && prev != curr
            && chords[i].function == HarmonicFunction::Dominant
        {
            Some(("half", "phrase pauses on dominant tension"))
        } else {
            None
        };
        if let Some((cadence_type, description)) = ctype {
            out.push(Cadence {
                cadence_type: cadence_type.to_string(),
                at: i,
                description: description.to_string(),
            });
        }
    }
    out
}

pub fn transpose_progression(
    from_key_text: &str,
    to_key_text: &str,
    progression: &[String],
) -> Result<Transposition, TonalError> {
    if progression.is_empty() {
        return Err(TonalError::EmptyProgression);
    }
    let from_key = Key::parse(from_key_text)?;
    let to_key = Key::parse(to_key_text)?;
    let semitones = (to_key.tonic.0 as i8 - from_key.tonic.0 as i8).rem_euclid(12);
    let analysis = analyze_progression(from_key_text, progression)?;
    let transposed = progression
        .iter()
        .map(|text| {
            let chord = Chord::parse(text)?;
            Ok(format!(
                "{}{}",
                chord
                    .root
                    .transpose(semitones as i16)
                    .name(to_key.prefer_flats()),
                chord.quality.suffix()
            ))
        })
        .collect::<Result<Vec<_>, TonalError>>()?;
    Ok(Transposition {
        from_key: from_key.name(),
        to_key: to_key.name(),
        semitones,
        original: progression.to_vec(),
        transposed,
        roman: analysis.chords.into_iter().map(|c| c.roman).collect(),
    })
}

pub fn generate_exercise(req: ExerciseRequest) -> Result<Exercise, TonalError> {
    let etype = req
        .exercise_type
        .unwrap_or_else(|| "cadence".to_string())
        .to_ascii_lowercase();
    let key_text = req.key.unwrap_or_else(|| "C".to_string());
    let key = Key::parse(&key_text)?;
    let seed = req.seed.unwrap_or(0) as usize;
    let diatonic = diatonic_triads(&key);
    match etype.as_str() {
        "transposition" | "transpose" => {
            let patterns = [vec![1, 5, 6, 4], vec![1, 4, 5, 1], vec![2, 5, 1]];
            let degrees = &patterns[seed % patterns.len()];
            let progression = degrees
                .iter()
                .map(|d| diatonic[*d - 1].symbol.clone())
                .collect::<Vec<_>>();
            let answer = degrees
                .iter()
                .map(|d| diatonic[*d - 1].roman.clone())
                .collect();
            Ok(Exercise {
                exercise_type: "transposition".to_string(),
                prompt: "Name the Roman numerals, then transpose by preserving them.".to_string(),
                key: key.name(),
                progression,
                answer,
                hint: "Roman numerals are the key-independent blueprint.".to_string(),
            })
        }
        _ => {
            let cadences = [
                (vec![2, 5, 1], "authentic"),
                (vec![4, 1], "plagal"),
                (vec![5, 6], "deceptive"),
                (vec![2, 5], "half"),
            ];
            let (degrees, answer) = &cadences[seed % cadences.len()];
            let progression = degrees
                .iter()
                .map(|d| diatonic[*d - 1].symbol.clone())
                .collect();
            Ok(Exercise {
                exercise_type: "cadence".to_string(),
                prompt: "Identify the cadence type created by the final two chords.".to_string(),
                key: key.name(),
                progression,
                answer: vec![answer.to_string()],
                hint: "Authentic V→I, plagal IV→I, deceptive V→vi, half ends on V.".to_string(),
            })
        }
    }
}

pub fn grade_exercise(req: GradeRequest) -> Result<GradeResult, TonalError> {
    let generated = generate_exercise(ExerciseRequest {
        exercise_type: Some(req.exercise_type.clone()),
        key: Some(req.key.clone()),
        seed: Some(0),
    })?;
    let expected = if req.progression == generated.progression {
        generated.answer
    } else if req.exercise_type.eq_ignore_ascii_case("cadence") {
        let analysis = analyze_progression(&req.key, &req.progression)?;
        let last = analysis
            .cadences
            .last()
            .map(|c| c.cadence_type.clone())
            .unwrap_or_else(|| "unknown".to_string());
        vec![last]
    } else {
        analyze_progression(&req.key, &req.progression)?
            .chords
            .into_iter()
            .map(|c| c.roman)
            .collect()
    };
    let normalize = |v: &[String]| -> HashSet<String> {
        v.iter().map(|s| s.trim().to_ascii_lowercase()).collect()
    };
    let correct = normalize(&expected) == normalize(&req.answer);
    Ok(GradeResult {
        correct,
        score: if correct { 100 } else { 0 },
        expected: expected.clone(),
        received: req.answer,
        feedback: if correct {
            "Correct — you identified the harmonic function.".to_string()
        } else {
            format!("Not quite. Expected {:?}.", expected)
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_enharmonic_pitches() {
        assert_eq!(
            PitchClass::from_str("Db").unwrap(),
            PitchClass::from_str("C#").unwrap()
        );
    }
    #[test]
    fn parses_chord_quality() {
        assert_eq!(
            Chord::parse("Bbmin7").unwrap().quality,
            ChordQuality::Minor7
        );
    }
    #[test]
    fn major_key_diatonic_triads_are_correct() {
        let k = Key::parse("C").unwrap();
        let r: Vec<_> = diatonic_triads(&k).into_iter().map(|c| c.roman).collect();
        assert_eq!(r, vec!["I", "ii", "iii", "IV", "V", "vi", "vii°"]);
    }
    #[test]
    fn minor_key_diatonic_triads_are_correct() {
        let k = Key::parse("Am").unwrap();
        let r: Vec<_> = diatonic_triads(&k).into_iter().map(|c| c.roman).collect();
        assert_eq!(r, vec!["i", "ii°", "III", "iv", "v", "VI", "VII"]);
    }
    #[test]
    fn analyzes_pop_progression() {
        let p = vecs(&["C", "G", "Am", "F"]);
        let a = analyze_progression("C", &p).unwrap();
        assert_eq!(
            a.chords
                .iter()
                .map(|c| c.roman.as_str())
                .collect::<Vec<_>>(),
            vec!["I", "V", "vi", "IV"]
        );
    }
    #[test]
    fn classifies_functions() {
        let a = analyze_progression("C", &vecs(&["Dm", "G", "C"])).unwrap();
        assert_eq!(a.chords[0].function, HarmonicFunction::Subdominant);
        assert_eq!(a.chords[1].function, HarmonicFunction::Dominant);
        assert_eq!(a.chords[2].function, HarmonicFunction::Tonic);
    }
    #[test]
    fn detects_authentic_cadence() {
        let a = analyze_progression("C", &vecs(&["G7", "C"])).unwrap();
        assert_eq!(a.cadences[0].cadence_type, "authentic");
    }
    #[test]
    fn detects_plagal_cadence() {
        let a = analyze_progression("C", &vecs(&["F", "C"])).unwrap();
        assert_eq!(a.cadences[0].cadence_type, "plagal");
    }
    #[test]
    fn detects_deceptive_cadence() {
        let a = analyze_progression("C", &vecs(&["G", "Am"])).unwrap();
        assert_eq!(a.cadences[0].cadence_type, "deceptive");
    }
    #[test]
    fn identifies_secondary_dominant() {
        let a = analyze_progression("C", &vecs(&["D7", "G", "C"])).unwrap();
        assert_eq!(a.chords[0].roman, "V7/V");
        assert_eq!(a.chords[0].function, HarmonicFunction::Secondary);
    }
    #[test]
    fn identifies_borrowed_flat_seven() {
        let a = analyze_progression("C", &vecs(&["Bb", "F", "C"])).unwrap();
        assert_eq!(a.chords[0].roman, "♭VII");
        assert_eq!(a.chords[0].function, HarmonicFunction::Borrowed);
    }
    #[test]
    fn transposes_progression() {
        let t = transpose_progression("C", "Eb", &vecs(&["C", "G", "Am", "F"])).unwrap();
        assert_eq!(t.transposed, vec!["Eb", "Bb", "Cm", "Ab"]);
        assert_eq!(t.roman, vec!["I", "V", "vi", "IV"]);
    }
    #[test]
    fn circle_has_twelve_nodes() {
        let c = circle_of_fifths();
        assert_eq!(c.nodes.len(), 12);
        assert_eq!(c.nodes[0].neighbors, vec!["F", "G"]);
    }
    #[test]
    fn generates_and_grades_cadence() {
        let ex = generate_exercise(ExerciseRequest {
            exercise_type: Some("cadence".into()),
            key: Some("C".into()),
            seed: Some(0),
        })
        .unwrap();
        let grade = grade_exercise(GradeRequest {
            exercise_type: ex.exercise_type,
            key: "C".into(),
            progression: ex.progression,
            answer: ex.answer,
        })
        .unwrap();
        assert!(grade.correct);
    }

    fn vecs(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }
}
