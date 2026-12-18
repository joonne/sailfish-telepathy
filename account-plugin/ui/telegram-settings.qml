import QtQuick 2.0
import Sailfish.Silica 1.0
import Sailfish.Accounts 1.0
import com.jolla.settings.accounts 1.0
import Nemo.DBus 2.0
import "TelegramGroups.js" as Groups
import "GalleryMedia.js" as Media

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
            contentHeight: header.height + mainSettings.height + mediaColumn.height + groupsColumn.height
                           + Theme.paddingLarge

            StandardAccountSettingsPullDownMenu {
                allowSync: false
                allowCredentialsUpdate: false
                onAccountDeletionRequested: {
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
                id: mediaColumn

                anchors.top: mainSettings.bottom
                width: parent.width

                TextSwitch {
                    id: gallerySwitch
                    text: qsTr("Save received media to Gallery")
                    description: qsTr("Off: photos and files stay with their messages only. Applies when the account next connects.")
                    onClicked: {
                        account.setConfigurationValue(root.accountProvider.serviceNames[0],
                                                      Media.key, checked)
                        account.sync()
                    }
                }
            }

            Column {
                id: groupsColumn

                anchors.top: mediaColumn.bottom
                width: parent.width

                SectionHeader { text: qsTr("Telegram groups") }

                Label {
                    visible: !haze.available
                    x: Theme.horizontalPageMargin
                    width: parent.width - 2 * Theme.horizontalPageMargin
                    wrapMode: Text.Wrap
                    color: Theme.secondaryHighlightColor
                    text: qsTr("Groups are listed while the account is connected.")
                }

                Repeater {
                    model: haze.groups

                    BackgroundItem {
                        id: groupItem
                        width: groupsColumn.width
                        onClicked: root.openGroup(modelData)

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
                    visible: haze.available && haze.groups.length === 0
                    x: Theme.horizontalPageMargin
                    width: parent.width - 2 * Theme.horizontalPageMargin
                    color: Theme.secondaryHighlightColor
                    text: qsTr("No groups")
                }
            }

            VerticalScrollDecorator {}
        }
    }

    // Opens the group in Messages: its conversation is made first if the
    // history has none, so that Messages opens it as a group.
    function openGroup(group) {
        var conversation = Groups.conversation(root.accountId, group)
        history.typedCall("EnsureRoom", [{ "type": "s", "value": conversation[0] },
                                         { "type": "s", "value": conversation[1] },
                                         { "type": "s", "value": group[1] }],
                          function (id) {
                              messages.typedCall("startConversation",
                                                 [{ "type": "s", "value": conversation[0] },
                                                  { "type": "s", "value": conversation[1] },
                                                  { "type": "b", "value": true }])
                          },
                          function () {})
    }

    // The account's group chats, which telepathy-haze lists while connected.
    DBusInterface {
        id: haze

        property string number
        property var groups: []
        property bool available

        service: "io.github.sailfish_telepathy.Haze"
        path: "/io/github/sailfish_telepathy/Haze"
        iface: "io.github.sailfish_telepathy.Haze.Share"
        watchServiceStatus: true

        function refresh() {
            if (number.length === 0)
                return
            typedCall("ListGroups", [{ "type": "s", "value": number }],
                      function (result) { haze.available = true; haze.groups = result },
                      function () { haze.available = false })
        }

        onNumberChanged: refresh()
        // Haze restarts with the connection: ask again when it is back.
        onStatusChanged: if (status === DBusInterface.Available) refresh()
    }

    DBusInterface {
        id: history
        service: "org.nemomobile.CommHistory"
        path: "/io/github/sailfish_telepathy/History"
        iface: "io.github.sailfish_telepathy.History"
    }

    DBusInterface {
        id: messages
        service: "org.sailfishos.Messages"
        path: "/"
        iface: "org.sailfishos.Messages"
    }

    Account {
        id: account
        identifier: root.accountId

        onStatusChanged: {
            if (status === Account.Initialized) {
                mainSettings.accountEnabled = account.enabled
                mainSettings.accountUserName = account.configurationValue(
                            root.accountProvider.serviceNames[0], "telepathy/param-account")
                haze.number = mainSettings.accountUserName
                gallerySwitch.checked = Media.savesToGallery(account.configurationValue(
                            root.accountProvider.serviceNames[0], Media.key))
            } else if (status === Account.Synced || status === Account.Error) {
                root.delayDeletion = false
            }
        }
    }
}
