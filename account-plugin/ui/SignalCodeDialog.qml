import QtQuick 2.0
import Sailfish.Silica 1.0

// The registration code Signal sent by SMS.
Dialog {
    id: root

    readonly property alias value: field.text

    canAccept: field.text.length > 0

    Column {
        width: parent.width

        DialogHeader {
            title: qsTr("Registration code")
        }

        TextField {
            id: field
            width: parent.width
            focus: true
            label: qsTr("Code from the SMS")
            inputMethodHints: Qt.ImhDigitsOnly | Qt.ImhNoPredictiveText
            EnterKey.enabled: text.length > 0
            EnterKey.iconSource: "image://theme/icon-m-enter-accept"
            EnterKey.onClicked: root.accept()
        }
    }
}
