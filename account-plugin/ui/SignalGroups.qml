import QtQuick 2.0
import Nemo.DBus 2.0
import "SignalGroups.js" as Groups

// Client for the Signal account's groups, which telepathy-signal offers
// while the account is connected (src/groupsadaptor.h in github.com/joonne/telepathy-signal).
DBusInterface {
    id: root

    // The account's E.164 number.
    property string number
    // The groups as the Groups interface lists them. Not named groups: QML
    // would then clash its change signal with the GroupsChanged handler.
    property var entries: []
    // False until telepathy-signal answers: the account is not connected.
    property bool available

    function refresh() { typedCall("ListGroups", [], _listed, _unavailable) }
    function accept(id) { typedCall("Accept", [{ "type": "s", "value": id }], _sent, _unavailable) }
    function decline(id) { typedCall("Decline", [{ "type": "s", "value": id }], _sent, _unavailable) }

    // Nemo.DBus only waits for the reply, and so only reports errors, when the
    // success callback is a function.
    function _sent() {}
    function _listed(groups) {
        root.available = true
        root.entries = groups
    }
    function _unavailable() { root.available = false }

    service: "org.freedesktop.Telepathy.ConnectionManager.signal"
    path: number.length > 0 ? Groups.path(number) : ""
    iface: "io.github.sailfish_telepathy.Signal.Groups"
    signalsEnabled: true

    onPathChanged: if (path.length > 0) refresh()

    // telepathy-signal restarts with the connection: ask again when it is back.
    watchServiceStatus: true
    onStatusChanged: if (status === DBusInterface.Available && path.length > 0) refresh()

    // D-Bus signal GroupsChanged(groups)
    function groupsChanged(groups) {
        root.available = true
        root.entries = groups
    }
}
