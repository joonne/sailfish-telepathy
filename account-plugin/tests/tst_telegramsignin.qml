import QtQuick 2.0
import QtTest 1.0
import "../ui/TelegramSignIn.js" as SignIn
import "../ui/TelegramAccount.js" as TelegramAccount

TestCase {
    name: "TelegramSignIn"

    function test_a_code_prompt_asks_for_digits() {
        var prompt = SignIn.prompt("code", "Code sent via: SMS")
        compare(prompt.title, "Login code")
        compare(prompt.detail, "Code sent via: SMS")
        compare(prompt.masked, false)
        compare(prompt.inputMethodHints, Qt.ImhDigitsOnly)
    }

    // Users entered a code where Telegram wanted their two-step password.
    function test_the_password_prompt_says_it_is_not_a_code() {
        var prompt = SignIn.prompt("password", "Hint: cat")
        compare(prompt.masked, true)
        verify(prompt.detail.indexOf("not a code") >= 0)
        verify(prompt.detail.indexOf("Hint: cat") > 0)
    }

    function test_e_mail_prompts() {
        compare(SignIn.prompt("email", "").inputMethodHints, Qt.ImhEmailCharactersOnly)
        compare(SignIn.prompt("email-code", "").inputMethodHints, Qt.ImhDigitsOnly)
    }

    function test_states_without_input_have_no_prompt() {
        compare(SignIn.prompt("connecting", ""), null)
        compare(SignIn.prompt("done", ""), null)
    }

    // Mission Control's object for the account, to reconnect it after signing in again.
    function test_account_path_names_the_haze_account() {
        compare(TelegramAccount.path(7), "/org/freedesktop/Telepathy/Account/haze/telegram_tdlib/telegram_7")
    }
}
