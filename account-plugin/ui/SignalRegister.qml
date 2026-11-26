import QtQuick 2.0
import Nemo.DBus 2.0

// Client for the signal-register service; the interface is defined in
// signal-register/data/io.github.sailfish_telepathy.SignalRegister.xml.
DBusInterface {
    id: root

    property string registrationState: "idle"
    property string detail

    signal callFailed(string message)

    function start(phone) { typedCall("Start", [{ "type": "s", "value": phone }], undefined, _failed) }
    function submit(value) { typedCall("Submit", [{ "type": "s", "value": value }], undefined, _failed) }
    function cancel() { typedCall("Cancel", [], undefined, _failed) }

    function _failed(error, message) { root.callFailed(message) }

    service: "io.github.sailfish_telepathy.SignalRegister"
    path: "/io/github/sailfish_telepathy/SignalRegister"
    iface: "io.github.sailfish_telepathy.SignalRegister"
    signalsEnabled: true

    // D-Bus signal StateChanged(state, detail)
    function stateChanged(state, detail) {
        root.detail = detail
        root.registrationState = state
    }
}
