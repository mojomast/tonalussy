use tonal::{analyze_progression, circle_of_fifths};

#[test]
fn library_smoke_test_circle_and_analysis() {
    assert_eq!(circle_of_fifths().nodes.len(), 12);
    let progression = vec!["C".to_string(), "G".to_string(), "C".to_string()];
    let analysis = analyze_progression("C", &progression).unwrap();
    assert_eq!(analysis.chords[0].roman, "I");
    assert_eq!(analysis.cadences[0].cadence_type, "authentic");
}
