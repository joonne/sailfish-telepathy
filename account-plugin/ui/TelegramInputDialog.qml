import QtQuick 2.0
import Sailfish.Silica 1.0

// One answer to a login prompt: code, password or e-mail.
Dialog {
    id: root

    property alias title: header.title
    property alias label: field.label
    property alias detail: detailLabel.text
    property bool masked
    property int inputMethodHints: Qt.ImhNone
    readonly property alias value: field.text

    canAccept: field.text.length > 0

    Column {
        width: parent.width

        DialogHeader {
            id: header
        }

        Label {
            id: detailLabel
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * x
            visible: text.length > 0
            wrapMode: Text.Wrap
            color: Theme.highlightColor
        }

        TextField {
            id: field
            width: parent.width
            focus: true
            echoMode: root.masked ? TextInput.Password : TextInput.Normal
            inputMethodHints: root.inputMethodHints | Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase
            EnterKey.enabled: text.length > 0
            EnterKey.iconSource: "image://theme/icon-m-enter-accept"
            EnterKey.onClicked: root.accept()
        }
    }
}
