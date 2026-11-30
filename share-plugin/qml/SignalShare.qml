import QtQuick 2.6
import Sailfish.Silica 1.0
import Sailfish.Accounts 1.0
import Nemo.DBus 2.0
import org.nemomobile.commhistory 1.0
import "SignalShare.js" as Share

// Shares files to one of a Signal account's conversations: telepathy-signal
// sends them and shows them in the conversation.
Item {
    id: root

    property var shareAction
    property string number
    property var chats: []
    property bool failed
    // One share per page: a second tap while the first is sending is ignored.
    property bool sending

    function refresh() {
        root.chats = Share.chats(groupModel.contactGroups,
                                 Share.accountPath(shareAction.selectedTransferMethodInfo.accountId))
    }

    function send(chat) {
        if (root.sending)
            return
        root.sending = true
        root.failed = false
        // The sharing app may be sandboxed: telepathy-signal reads the files
        // through descriptors.
        shareAction.replaceFileResourcesWithFileDescriptors()
        // An untyped call, as the MMS share does: it carries the descriptors.
        telepathySignal.call("ShareFiles", [chat, shareAction.toConfiguration(), caption.text],
                             function (sent) {
                                 if (sent)
                                     shareAction.done()
                                 else
                                     root.failed = true
                                 root.sending = false
                             },
                             function () {
                                 root.failed = true
                                 root.sending = false
                             })
    }

    width: parent.width
    height: Math.min(column.height, maxShareUiHeight)

    Account {
        identifier: shareAction.selectedTransferMethodInfo.accountId
        onStatusChanged: {
            if (status === Account.Initialized)
                root.number = configurationValue("signal", "telepathy/param-account")
        }
    }

    DBusInterface {
        id: telepathySignal
        service: "org.freedesktop.Telepathy.ConnectionManager.signal"
        path: root.number.length > 0 ? Share.sharePath(root.number) : ""
        iface: "io.github.sailfish_telepathy.Signal.Share"
    }

    CommGroupManager {
        id: groupManager
        useBackgroundThread: true
    }

    CommContactGroupModel {
        id: groupModel
        manager: groupManager
        onModelReady: root.refresh()
        onContactGroupCreated: root.refresh()
        onContactGroupChanged: root.refresh()
        onContactGroupRemoved: root.refresh()
    }

    Column {
        id: column
        width: parent.width

        TextField {
            id: caption
            width: parent.width
            label: qsTr("Caption")
            placeholderText: qsTr("Add a caption")
        }

        BusyIndicator {
            anchors.horizontalCenter: parent.horizontalCenter
            size: BusyIndicatorSize.Medium
            running: root.sending
            visible: running
        }

        Label {
            visible: root.failed
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * Theme.horizontalPageMargin
            wrapMode: Text.Wrap
            color: Theme.highlightColor
            text: qsTr("Could not share. Is the Signal account connected?")
        }

        Label {
            visible: root.chats.length === 0
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * Theme.horizontalPageMargin
            wrapMode: Text.Wrap
            color: Theme.secondaryHighlightColor
            text: qsTr("No Signal conversations yet")
        }

        Repeater {
            model: root.chats

            BackgroundItem {
                width: column.width
                enabled: !root.sending
                onClicked: root.send(modelData.chat)

                Label {
                    x: Theme.horizontalPageMargin
                    width: parent.width - 2 * Theme.horizontalPageMargin
                    anchors.verticalCenter: parent.verticalCenter
                    truncationMode: TruncationMode.Fade
                    text: modelData.label
                }
            }
        }
    }
}
