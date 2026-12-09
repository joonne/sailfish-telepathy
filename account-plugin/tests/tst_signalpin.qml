import QtQuick 2.0
import QtTest 1.0
import "../ui/SignalPin.js" as Pin

TestCase {
    name: "SignalPin"

    function test_problem_none_when_both_entries_are_the_same_pin() {
        compare(Pin.problem("2580", "2580"), "")
    }

    // signal-register drops the spaces too.
    function test_problem_none_when_entries_differ_only_by_spaces_around() {
        compare(Pin.problem(" 2580", "2580 "), "")
    }

    function test_problem_not_a_pin_data() {
        return [
            { tag: "empty", pin: "" },
            { tag: "three digits", pin: "258" },
            { tag: "letters", pin: "25a0" },
            { tag: "space inside", pin: "25 80" }
        ]
    }

    function test_problem_not_a_pin(data) {
        compare(Pin.problem(data.pin, data.pin), "notPin")
    }

    function test_problem_different_when_entries_differ() {
        compare(Pin.problem("2580", "2581"), "different")
    }

    function test_problem_not_a_pin_comes_before_different() {
        compare(Pin.problem("258", ""), "notPin")
    }

    function test_isPin_takes_four_or_more_digits_with_spaces_around() {
        compare(Pin.isPin(" 2580 "), true)
        compare(Pin.isPin("258011"), true)
    }

    function test_isPin_refuses_anything_else_data() {
        return [
            { tag: "empty", text: "" },
            { tag: "three digits", text: "258" },
            { tag: "letters", text: "25a0" },
            { tag: "space inside", text: "25 80" }
        ]
    }

    function test_isPin_refuses_anything_else(data) {
        compare(Pin.isPin(data.text), false)
    }
}
