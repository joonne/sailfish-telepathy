import QtQuick 2.6
import Sailfish.Silica 1.0
import Sailfish.Accounts 1.0
import Nemo.DBus 2.0
import org.nemomobile.commhistory 1.0
import "ChatShare.js" as Share

// Shares files to one of a Signal or Telegram account's conversations:
// telepathy-signal or Haze sends them, and they show in the conversation.
Item {
    id: root

    property var shareAction
    readonly property string service: Share.serviceOf(shareAction.selectedTransferMethodInfo.methodId)
    readonly property string accountPath: Share.accountPath(service, shareAction.selectedTransferMethodInfo.accountId)
    property string number
    property var chats: []
    property bool failed
    // One share per page: a second tap while the first is sending is ignored.
    property bool sending

    function refresh() {
        root.chats = Share.chats(groupModel.contactGroups, root.accountPath)
    }

    function finish(sent, eventId) {
        if (eventId >= 0)
            groupManager.setEventStatus(eventId, sent ? root.sentStatus : root.failedStatus)
        root.sending = false
        if (sent)
            shareAction.done()
        else
            root.failed = true
    }

    function share(entry, configuration, eventId) {
        var call = Share.shareCall(root.service, root.number, entry.chat, configuration,
                                   caption.text, eventId)
        sharing.service = call.service
        sharing.path = call.path
        sharing.iface = call.iface
        // An untyped call, as the MMS share does: it carries the descriptors.
        sharing.call(call.method, call.args,
                     function (sent) { root.finish(sent, eventId) },
                     function () { root.finish(false, eventId) })
    }

    function send(entry) {
        if (root.sending || root.number.length === 0)
            return
        root.sending = true
        root.failed = false
        // The sharing app may be sandboxed: the files go as descriptors.
        shareAction.replaceFileResourcesWithFileDescriptors()
        var configuration = shareAction.toConfiguration()
        if (!Share.writesHistory(root.service)) {
            share(entry, configuration, -1)
            return
        }
        // As Messages does: the message is in the history before it is sent,
        // and the send names its event.
        groupManager.createOutgoingMessageEvent(entry.group, root.accountPath, entry.chat,
                                                Share.sharedText(caption.text, configuration),
                                                function (eventId) {
                                                    share(entry, configuration, eventId)
                                                })
    }

    // CommHistory::Event's statuses
    readonly property int sentStatus: 2
    readonly property int failedStatus: 5

    width: parent.width
    height: Math.min(column.height, maxShareUiHeight)

    Account {
        identifier: shareAction.selectedTransferMethodInfo.accountId
        onStatusChanged: {
            if (status === Account.Initialized)
                root.number = configurationValue(root.service, "telepathy/param-account")
        }
    }

    DBusInterface {
        id: sharing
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
            text: root.service === "telegram"
                  ? qsTr("Could not share. Is the Telegram account connected?")
                  : qsTr("Could not share. Is the Signal account connected?")
        }

        Label {
            visible: root.chats.length === 0
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * Theme.horizontalPageMargin
            wrapMode: Text.Wrap
            color: Theme.secondaryHighlightColor
            text: root.service === "telegram" ? qsTr("No Telegram conversations yet")
                                              : qsTr("No Signal conversations yet")
        }

        Repeater {
            model: root.chats

            BackgroundItem {
                width: column.width
                enabled: !root.sending
                onClicked: root.send(modelData)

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
