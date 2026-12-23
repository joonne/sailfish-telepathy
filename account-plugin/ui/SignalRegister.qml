import QtQuick 2.0
import Nemo.DBus 2.0

// Client for the signal-register service; the interface is defined in
// signal-register/data/io.github.sailfish_telepathy.SignalRegister.xml.
DBusInterface {
    id: root

    property string registrationState: "idle"
    property string detail

    signal callFailed(string message)

    function start(phone) { typedCall("Start", [{ "type": "s", "value": phone }], _sent, _failed) }
    function link(phone) { typedCall("Link", [{ "type": "s", "value": phone }], _sent, _failed) }
    function relink(phone) { typedCall("Relink", [{ "type": "s", "value": phone }], _sent, _failed) }
    function submit(value) { typedCall("Submit", [{ "type": "s", "value": value }], _sent, _failed) }
    function cancel() { typedCall("Cancel", [], _sent, _failed) }
    // Answers with done() once set, or failed(message) with why not.
    function setPin(phone, pin, done, failed) {
        typedCall("SetPin", [{ "type": "s", "value": phone }, { "type": "s", "value": pin }],
                  function () { done() }, function (error, message) { failed(message) })
    }
    // Answers with answer(set): whether a PIN keeps registration lock on.
    function hasPin(phone, answer) {
        typedCall("HasPin", [{ "type": "s", "value": phone }],
                  function (set) { answer(set) }, function () {})
    }
    // Answers with answer(linked): whether the account is a linked device.
    function isLinked(phone, answer) {
        typedCall("IsLinked", [{ "type": "s", "value": phone }],
                  function (linked) { answer(linked) }, function () {})
    }
    function removePin(phone, done, failed) {
        typedCall("RemovePin", [{ "type": "s", "value": phone }],
                  function () { done() }, function (error, message) { failed(message) })
    }
    // Fire and forget: signal-register waits out Settings' cancel window.
    function forget(phone) { typedCall("Forget", [{ "type": "s", "value": phone }]) }

    // Nemo.DBus only waits for the reply, and so only reports errors, when the
    // success callback is a function.
    function _sent() {}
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
