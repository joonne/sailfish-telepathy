import QtQuick 2.0
import QtTest 1.0
import "../ui/SignalRegistration.js" as Registration

TestCase {
    name: "SignalRegistration"

    function test_parsePhone_strips_formatting_to_e164() {
        compare(Registration.parsePhone("+358 40 123-4567"), "+358401234567")
    }

    function test_parsePhone_rejects_non_e164_data() {
        return [
            { tag: "no country code", text: "040 123 4567" },
            { tag: "too short", text: "+358 40" },
            { tag: "too long", text: "+1234567890123456" },
            { tag: "letters", text: "+358 40 CALL ME" }
        ]
    }

    function test_parsePhone_rejects_non_e164(data) {
        compare(Registration.parsePhone(data.text), null)
    }

    function test_captchaToken_takes_token_from_signalcaptcha_url() {
        compare(Registration.captchaToken("signalcaptcha://signal-hcaptcha.x1.registration.y2"),
                "signal-hcaptcha.x1.registration.y2")
    }

    function test_captchaToken_ignores_other_urls_data() {
        return [
            { tag: "captcha page", url: "https://signalcaptchas.org/registration/generate" },
            { tag: "empty token", url: "signalcaptcha://" },
            { tag: "scheme elsewhere", url: "https://example.org/?next=signalcaptcha://x" }
        ]
    }

    function test_captchaToken_ignores_other_urls(data) {
        compare(Registration.captchaToken(data.url), null)
    }

    // Gecko cannot open signalcaptcha:// and shows its error page for it.
    function test_captchaFromErrorPage_takes_token_from_failed_address() {
        compare(Registration.captchaFromErrorPage(
                    "about:neterror?e=unknownProtocolFound&u=signalcaptcha%3A%2F%2Fsignal-hcaptcha.x1.registration.P1_Ab&c=UTF-8&d=x"),
                "signal-hcaptcha.x1.registration.P1_Ab")
    }

    function test_captchaFromErrorPage_ignores_other_pages_data() {
        return [
            { tag: "other failure", uri: "about:neterror?e=dnsNotFound&u=https%3A%2F%2Fsignalcaptchas.org%2F&c=UTF-8" },
            { tag: "no address", uri: "about:neterror?e=unknownProtocolFound&c=UTF-8" },
            { tag: "not an error page", uri: "https://signalcaptchas.org/?u=signalcaptcha%3A%2F%2Fx" },
            { tag: "bad escape", uri: "about:neterror?e=unknownProtocolFound&u=signalcaptcha%3A%2F%2F%E0%A4%A" }
        ]
    }

    function test_captchaFromErrorPage_ignores_other_pages(data) {
        compare(Registration.captchaFromErrorPage(data.uri), null)
    }

    function test_qrModules_reads_rows_of_dark_and_light() {
        compare(Registration.qrModules("110\n011\n101"),
                { size: 3, dark: [[true, true, false], [false, true, true], [true, false, true]] })
    }

    function test_qrModules_refuses_what_is_no_square_code_data() {
        return [
            { tag: "empty", text: "" },
            { tag: "not square", text: "110\n011" },
            { tag: "ragged", text: "110\n01\n101" },
            { tag: "other characters", text: "1x0\n011\n101" }
        ]
    }

    function test_qrModules_refuses_what_is_no_square_code(data) {
        compare(Registration.qrModules(data.text), null)
    }

    function test_accountPath_is_mission_controls_signal_account() {
        compare(Registration.accountPath(7), "/org/freedesktop/Telepathy/Account/signal/signal/signal_7")
    }
}
