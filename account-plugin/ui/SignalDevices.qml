import QtQuick 2.0
import Nemo.DBus 2.0
import "SignalGroups.js" as Groups

// Client for the devices linked to the Signal account, which telepathy-signal
// offers while the account is connected, on the same object as its groups
// (src/groupsadaptor.h in github.com/joonne/telepathy-signal).
DBusInterface {
    id: root

    // The account's E.164 number.
    property string number
    // The devices as the Devices interface lists them, the phone included.
    property var entries: []
    // False until telepathy-signal answers: the account is not connected.
    property bool available

    // Whether the device last given to link() was linked.
    signal linkFinished(bool linked)

    function refresh() { typedCall("ListDevices", [], _listed, _unavailable) }
    // url is the device's QR code's text.
    function link(url) {
        typedCall("LinkDevice", [{ "type": "s", "value": url }], _sent,
                  function () { root.available = false; root.linkFinished(false) })
    }
    function unlink(id) { typedCall("UnlinkDevice", [{ "type": "u", "value": id }], _sent, _unavailable) }

    // Nemo.DBus only waits for the reply, and so only reports errors, when the
    // success callback is a function.
    function _sent() {}
    function _listed(devices) {
        root.available = true
        root.entries = devices
    }
    function _unavailable() { root.available = false }

    service: "org.freedesktop.Telepathy.ConnectionManager.signal"
    path: number.length > 0 ? Groups.path(number) : ""
    iface: "io.github.sailfish_telepathy.Signal.Devices"
    signalsEnabled: true

    onPathChanged: if (path.length > 0) refresh()

    // telepathy-signal restarts with the connection: ask again when it is back.
    watchServiceStatus: true
    onStatusChanged: if (status === DBusInterface.Available && path.length > 0) refresh()

    // D-Bus signal DevicesChanged(devices)
    function devicesChanged(devices) {
        root.available = true
        root.entries = devices
    }

    // D-Bus signal DeviceLinked(linked)
    function deviceLinked(linked) { root.linkFinished(linked) }
}
