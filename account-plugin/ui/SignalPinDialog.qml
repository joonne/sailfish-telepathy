import QtQuick 2.0
import Sailfish.Silica 1.0
import "SignalPin.js" as Pin

// A new Signal PIN, entered twice.
Dialog {
    id: root

    readonly property string pin: pinField.text.trim()
    readonly property string _problem: Pin.problem(pinField.text, againField.text)

    canAccept: _problem === ""

    Column {
        width: parent.width

        DialogHeader {
            title: qsTr("Set PIN")
        }

        Label {
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * Theme.horizontalPageMargin
            wrapMode: Text.Wrap
            color: Theme.highlightColor
            text: qsTr("The PIN keeps your Signal account key with Signal and turns on registration lock: registering this number on another phone then needs the PIN. Keep it safe; it cannot be shown again.")
        }

        PasswordField {
            id: pinField
            width: parent.width
            focus: true
            label: qsTr("PIN, at least four digits")
            inputMethodHints: Qt.ImhDigitsOnly | Qt.ImhNoPredictiveText
            errorHighlight: text.length > 0 && !activeFocus && root._problem === "notPin"
            EnterKey.iconSource: "image://theme/icon-m-enter-next"
            EnterKey.onClicked: againField.focus = true
        }

        PasswordField {
            id: againField
            width: parent.width
            label: root._problem === "different" && text.length > 0
                   ? qsTr("The PINs differ") : qsTr("PIN again")
            inputMethodHints: Qt.ImhDigitsOnly | Qt.ImhNoPredictiveText
            errorHighlight: text.length > 0 && root._problem === "different"
            EnterKey.enabled: root.canAccept
            EnterKey.iconSource: "image://theme/icon-m-enter-accept"
            EnterKey.onClicked: root.accept()
        }
    }
}
