use wiggly::mouse::{
    GRACE_PERIOD_IN_MS, MANUAL_MOVEMENT_THRESHOLD_IN_PX, MouseError, calculate_offset,
    convert_error, is_manual_movement, is_permission_error, is_within_grace_period,
};

#[test]
fn given_message_with_permission_when_checking_error_then_returns_true() {
    let has_permission_error = is_permission_error("access denied due to permission");

    assert!(has_permission_error);
}

#[test]
fn given_message_without_permission_when_checking_error_then_returns_false() {
    let has_permission_error = is_permission_error("connection timeout");

    assert!(!has_permission_error);
}

#[test]
fn given_empty_message_when_checking_error_then_returns_false() {
    let has_permission_error = is_permission_error("");

    assert!(!has_permission_error);
}

#[test]
fn given_permission_error_when_converting_then_returns_permission_denied() {
    let error = convert_error("permission denied");

    assert!(matches!(error, MouseError::PermissionDenied));
}

#[test]
fn given_generic_error_when_converting_then_returns_other_with_message() {
    let error = convert_error("connection failed");

    assert!(matches!(error, MouseError::Other(msg) if msg == "connection failed"));
}

#[test]
fn given_delta_above_threshold_when_checking_movement_then_returns_true() {
    let is_manual = is_manual_movement(10, 0);

    assert!(is_manual);
}

#[test]
fn given_delta_at_threshold_when_checking_movement_then_returns_false() {
    let is_manual = is_manual_movement(
        MANUAL_MOVEMENT_THRESHOLD_IN_PX,
        MANUAL_MOVEMENT_THRESHOLD_IN_PX,
    );

    assert!(!is_manual);
}

#[test]
fn given_delta_below_threshold_when_checking_movement_then_returns_false() {
    let is_manual = is_manual_movement(2, 3);

    assert!(!is_manual);
}

#[test]
fn given_should_move_left_when_calculating_offset_then_returns_negative_radius() {
    let offset = calculate_offset(true, 10);

    assert_eq!(offset, -10);
}

#[test]
fn given_should_not_move_left_when_calculating_offset_then_returns_positive_radius() {
    let offset = calculate_offset(false, 10);

    assert_eq!(offset, 10);
}

#[test]
fn given_elapsed_below_grace_period_when_checking_then_returns_true() {
    let is_within = is_within_grace_period(1000);

    assert!(is_within);
}

#[test]
fn given_elapsed_at_grace_period_when_checking_then_returns_false() {
    let is_within = is_within_grace_period(GRACE_PERIOD_IN_MS);

    assert!(!is_within);
}

#[test]
fn given_elapsed_above_grace_period_when_checking_then_returns_false() {
    let is_within = is_within_grace_period(3000);

    assert!(!is_within);
}
