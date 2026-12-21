use signal_register::qr::rows;

#[test]
fn rows_make_a_square_of_dark_and_light_modules() {
    let qr = rows("sgnl://linkdevice?uuid=x&pub_key=y").unwrap();
    let lines: Vec<&str> = qr.lines().collect();

    assert!(lines.iter().all(|line| line.len() == lines.len()));
    assert!(
        lines
            .iter()
            .all(|line| line.chars().all(|c| c == '0' || c == '1'))
    );
}

#[test]
fn rows_start_with_the_finder_pattern() {
    let qr = rows("sgnl://linkdevice?uuid=x&pub_key=y").unwrap();
    let lines: Vec<&str> = qr.lines().collect();

    assert!(lines[0].starts_with("11111110"));
    assert!(lines[1].starts_with("10000010"));
    assert!(lines[2].starts_with("10111010"));
}
