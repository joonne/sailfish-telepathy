import QtQuick 2.0
import Nemo.DBus 2.0

// Client for the telegram-tdlib-login service. The service cancels the login
// when this client disconnects from the session bus.
DBusInterface {
    id: root

    property string loginState: "idle"
    property string detail
    property string account     // normalised phone number; names the TDLib session

    signal callFailed(string message)

    function start(phone) {
        typedCall("Start", [{ "type": "s", "value": phone }],
                  function (account) { root.account = account }, _failed)
    }
    function submit(value) { typedCall("Submit", [{ "type": "s", "value": value }], undefined, _failed) }
    function cancel() { typedCall("Cancel", [], undefined, _failed) }

    function _failed(error, message) { root.callFailed(message) }

    service: "io.github.sailfish_telepathy.TelegramLogin"
    path: "/io/github/sailfish_telepathy/TelegramLogin"
    iface: "io.github.sailfish_telepathy.TelegramLogin"
    signalsEnabled: true

    // D-Bus signal StateChanged(state, detail)
    function stateChanged(state, detail) {
        root.detail = detail
        root.loginState = state
    }
}
