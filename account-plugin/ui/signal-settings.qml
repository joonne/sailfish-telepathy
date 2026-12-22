import QtQuick 2.0
import Sailfish.Silica 1.0
import Sailfish.Accounts 1.0
import Nemo.DBus 2.0
import com.jolla.settings.accounts 1.0
import "SignalDevices.js" as Devices
import "GalleryMedia.js" as Media
import "SignalGroups.js" as Groups
import "SignalPin.js" as Pin

AccountSettingsAgent {
    id: root

    // The PIN since the page opened: "" before, then "setting", "set" or
    // "failed", or "removing", "removed" or "removeFailed".
    property string pinState
    property string pinDetail
    // A PIN set before, as signal-register knows.
    property bool hadPin
    // This phone is linked to Signal on another phone, which keeps the PIN
    // and the linked devices.
    property bool linkedDevice

    function _setPin(pin) {
        pinState = "setting"
        register.setPin(mainSettings.accountUserName, pin,
                        function () { root.pinState = "set" },
                        function (message) {
                            root.pinDetail = message
                            root.pinState = "failed"
                        })
    }

    function _removePin() {
        pinState = "removing"
        register.removePin(mainSettings.accountUserName,
                           function () { root.pinState = "removed" },
                           function (message) {
                               root.pinDetail = message
                               root.pinState = "removeFailed"
                           })
    }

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
            contentHeight: header.height + mainSettings.height + mediaColumn.height + pinColumn.height
                           + groupsColumn.height + devicesColumn.height + Theme.paddingLarge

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
                id: pinColumn

                anchors.top: mediaColumn.bottom
                width: parent.width
                visible: !root.linkedDevice
                height: visible ? implicitHeight : 0

                SectionHeader { text: qsTr("PIN") }

                Label {
                    x: Theme.horizontalPageMargin
                    width: parent.width - 2 * Theme.horizontalPageMargin
                    wrapMode: Text.Wrap
                    color: root.pinState === "failed" || root.pinState === "removeFailed"
                           ? Theme.errorColor : Theme.highlightColor
                    text: {
                        switch (root.pinState) {
                        case "setting": return qsTr("Setting the PIN…")
                        case "set": return qsTr("PIN set. Registration lock is on.")
                        case "failed": return root.pinDetail
                        case "removing": return qsTr("Removing the PIN…")
                        case "removed": return qsTr("PIN removed. Registration lock is off.")
                        case "removeFailed": return root.pinDetail
                        default: return root.hadPin
                                 ? qsTr("PIN set. Registration lock is on.")
                                 : qsTr("A PIN lets you register this number again, and keeps others from registering it.")
                        }
                    }
                }

                Item {
                    width: 1
                    height: Theme.paddingLarge
                }

                ButtonLayout {
                    Button {
                        text: Pin.hasPin(root.hadPin, root.pinState)
                              ? qsTr("Change PIN") : qsTr("Set PIN")
                        enabled: !Pin.busy(root.pinState) && mainSettings.accountUserName !== ""
                        onClicked: {
                            var dialog = pageStack.push(Qt.resolvedUrl("SignalPinDialog.qml"))
                            dialog.accepted.connect(function () { root._setPin(dialog.pin) })
                        }
                    }

                    Button {
                        visible: Pin.hasPin(root.hadPin, root.pinState)
                        text: qsTr("Remove PIN")
                        enabled: Pin.canRemove(root.hadPin, root.pinState)
                                 && mainSettings.accountUserName !== ""
                        onClicked: {
                            var dialog = pageStack.push(Qt.resolvedUrl("SignalRemovePinDialog.qml"))
                            dialog.accepted.connect(root._removePin)
                        }
                    }
                }
            }

            Column {
                id: groupsColumn

                property var sections: Groups.sections(groups.entries)

                anchors.top: pinColumn.bottom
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

            Column {
                id: devicesColumn

                property var linked: Devices.linked(devices.entries)

                anchors.top: groupsColumn.bottom
                visible: !root.linkedDevice
                height: visible ? implicitHeight : 0
                width: parent.width

                SectionHeader { text: qsTr("Linked devices") }

                Label {
                    x: Theme.horizontalPageMargin
                    width: parent.width - 2 * Theme.horizontalPageMargin
                    wrapMode: Text.Wrap
                    color: Theme.highlightColor
                    text: devices.available
                          ? qsTr("Signal Desktop and other devices link to this phone, which stays the primary device.")
                          : qsTr("Connect the account to see its linked devices.")
                }

                Repeater {
                    model: devicesColumn.linked

                    ListItem {
                        id: deviceItem
                        width: devicesColumn.width
                        menu: ContextMenu {
                            MenuItem {
                                text: qsTr("Unlink")
                                onClicked: {
                                    var id = modelData.id
                                    deviceItem.remorseDelete(function () { devices.unlink(id) })
                                }
                            }
                        }

                        Label {
                            x: Theme.horizontalPageMargin
                            width: parent.width - 2 * Theme.horizontalPageMargin
                            anchors.verticalCenter: parent.verticalCenter
                            truncationMode: TruncationMode.Fade
                            color: deviceItem.highlighted ? Theme.highlightColor : Theme.primaryColor
                            text: Devices.displayName(modelData, qsTr("Unnamed device"))
                        }
                    }
                }

                Item {
                    width: 1
                    height: Theme.paddingLarge
                }

                ButtonLayout {
                    Button {
                        text: qsTr("Link a device")
                        enabled: devices.available
                        onClicked: pageStack.push(Qt.resolvedUrl("SignalLinkDevicePage.qml"),
                                                  { "devices": devices })
                    }
                }
            }

            VerticalScrollDecorator {}
        }
    }

    SignalGroups {
        id: groups
    }

    SignalDevices {
        id: devices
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
                devices.number = mainSettings.accountUserName
                gallerySwitch.checked = Media.savesToGallery(account.configurationValue(
                            root.accountProvider.serviceNames[0], Media.key))
                register.hasPin(mainSettings.accountUserName,
                                function (set) { root.hadPin = set })
                register.isLinked(mainSettings.accountUserName,
                                  function (linked) { root.linkedDevice = linked })
            } else if (status === Account.Synced || status === Account.Error) {
                root.delayDeletion = false
            }
        }
    }
}
