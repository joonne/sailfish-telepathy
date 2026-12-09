import QtQuick 2.0
import Sailfish.Silica 1.0
import "SignalPin.js" as Pin

// The PIN of a number with registration lock, during registration.
Dialog {
    id: root

    readonly property alias value: field.text
    // Why the PIN is asked again (a wrong PIN, Signal unreachable), or empty.
    property string message

    canAccept: Pin.isPin(field.text)

    Column {
        width: parent.width

        DialogHeader {
            title: qsTr("Signal PIN")
        }

        Label {
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * Theme.horizontalPageMargin
            wrapMode: Text.Wrap
            color: Theme.highlightColor
            text: qsTr("This number has a registration lock. Enter the Signal PIN set for it to register it here.")
        }

        Label {
            visible: root.message.length > 0
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * Theme.horizontalPageMargin
            topPadding: Theme.paddingMedium
            wrapMode: Text.Wrap
            color: Theme.errorColor
            text: root.message
        }

        PasswordField {
            id: field
            width: parent.width
            focus: true
            label: qsTr("PIN")
            inputMethodHints: Qt.ImhDigitsOnly | Qt.ImhNoPredictiveText
            EnterKey.enabled: root.canAccept
            EnterKey.iconSource: "image://theme/icon-m-enter-accept"
            EnterKey.onClicked: root.accept()
        }
    }
}
