import QtQuick 2.0
import Sailfish.Silica 1.0

// Confirms removing the Signal PIN, saying what goes with it.
Dialog {
    Column {
        width: parent.width

        DialogHeader {
            title: qsTr("Remove PIN")
            acceptText: qsTr("Remove")
        }

        Label {
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * Theme.horizontalPageMargin
            wrapMode: Text.Wrap
            color: Theme.highlightColor
            text: qsTr("Registration lock turns off, and Signal deletes the copy of your account key it keeps under the PIN. Anyone who gets a code sent to your number can then register it, and registering this number again no longer brings back your groups and contacts.")
        }
    }
}
