import QtQuick 2.0
import Sailfish.Silica 1.0
import Sailfish.Accounts 1.0
import Nemo.DBus 2.0
import com.jolla.settings.accounts 1.0
import "SignalGroups.js" as Groups

AccountSettingsAgent {
    id: root

    function _save(blocking) {
        account.enabled = mainSettings.accountEnabled
        account.displayName = mainSettings.accountDisplayName
        if (blocking)
            account.blockingSync()
        else
            account.sync()
    }

    initialPage: Page {
        onPageContainerChanged: {
            if (pageContainer === null) {
                root.delayDeletion = true
                root._save(false)
            }
        }

        Component.onDestruction: {
            // Settings closed while this page is open: save before the process exits.
            if (status === PageStatus.Active)
                root._save(true)
        }

        SilicaFlickable {
            anchors.fill: parent
            contentHeight: header.height + mainSettings.height + groupsColumn.height
                           + Theme.paddingLarge

            StandardAccountSettingsPullDownMenu {
                allowSync: false
                allowCredentialsUpdate: false
                onAccountDeletionRequested: {
                    // Its Signal data goes once the deletion is not cancelled.
                    register.forget(mainSettings.accountUserName)
                    root.accountDeletionRequested()
                    pageStack.pop()
                }
            }

            PageHeader {
                id: header
                title: root.accountsHeaderText
            }

            AccountMainSettingsDisplay {
                id: mainSettings
                anchors.top: header.bottom
                accountProvider: root.accountProvider
                accountDisplayName: account.displayName

                // Going offline should not wait for the page to close.
                onAccountEnabledChanged: {
                    if (account.status !== Account.Initialized && account.status !== Account.Synced)
                        return
                    if (account.enabled === accountEnabled)
                        return
                    account.enabled = accountEnabled
                    account.sync()
                }
            }

            Column {
                id: groupsColumn

                property var sections: Groups.sections(groups.entries)

                anchors.top: mainSettings.bottom
                width: parent.width

                SectionHeader { text: qsTr("Signal groups") }

                Label {
                    visible: !groups.available
                    x: Theme.horizontalPageMargin
                    width: parent.width - 2 * Theme.horizontalPageMargin
                    wrapMode: Text.Wrap
                    color: Theme.highlightColor
                    text: qsTr("Connect the account to see its groups.")
                }

                Repeater {
                    model: groupsColumn.sections.invitations

                    Column {
                        width: groupsColumn.width

                        Label {
                            x: Theme.horizontalPageMargin
                            width: parent.width - 2 * Theme.horizontalPageMargin
                            truncationMode: TruncationMode.Fade
                            text: qsTr("Invitation: %1").arg(
                                      Groups.displayTitle(modelData, qsTr("Unnamed group")))
                        }

                        ButtonLayout {
                            Button {
                                visible: Groups.canAccept(modelData)
                                text: qsTr("Accept")
                                onClicked: groups.accept(modelData.id)
                            }
                            Button {
                                text: qsTr("Decline")
                                onClicked: groups.decline(modelData.id)
                            }
                        }
                    }
                }

                Repeater {
                    model: groupsColumn.sections.groups

                    BackgroundItem {
                        id: groupItem
                        width: groupsColumn.width
                        onClicked: messages.open(Groups.conversation(root.accountId, modelData))

                        Label {
                            x: Theme.horizontalPageMargin
                            width: parent.width - 2 * Theme.horizontalPageMargin
                            anchors.verticalCenter: parent.verticalCenter
                            truncationMode: TruncationMode.Fade
                            color: groupItem.highlighted ? Theme.highlightColor : Theme.primaryColor
                            text: Groups.displayTitle(modelData, qsTr("Unnamed group"))
                        }
                    }
                }

                Label {
                    visible: groups.available && groups.entries.length === 0
                    x: Theme.horizontalPageMargin
                    width: parent.width - 2 * Theme.horizontalPageMargin
                    color: Theme.secondaryHighlightColor
                    text: qsTr("No groups")
                }
            }

            VerticalScrollDecorator {}
        }
    }

    SignalGroups {
        id: groups
    }

    SignalRegister {
        id: register
    }

    // Opens a conversation in Messages.
    DBusInterface {
        id: messages
        service: "org.sailfishos.Messages"
        path: "/"
        iface: "org.sailfishos.Messages"

        function open(conversation) {
            typedCall("startConversation", [{ "type": "s", "value": conversation[0] },
                                             { "type": "s", "value": conversation[1] },
                                             { "type": "b", "value": true }])
        }
    }

    Account {
        id: account
        identifier: root.accountId

        onStatusChanged: {
            if (status === Account.Initialized) {
                mainSettings.accountEnabled = account.enabled
                mainSettings.accountUserName = account.configurationValue(
                            root.accountProvider.serviceNames[0], "telepathy/param-account")
                groups.number = mainSettings.accountUserName
            } else if (status === Account.Synced || status === Account.Error) {
                root.delayDeletion = false
            }
        }
    }
}
