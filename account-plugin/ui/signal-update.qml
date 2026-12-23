import QtQuick 2.0
import Sailfish.Silica 1.0
import Sailfish.Accounts 1.0
import com.jolla.settings.accounts 1.0
import Nemo.DBus 2.0
import "SignalRegistration.js" as Registration

// Opened by Settings for an account marked as needing sign-in (Signal
// refused its login). A linked device that Signal on the other phone
// unlinked links again in place, keeping the account; then Mission Control
// reconnects it, which it does not do by itself after a failed sign-in.
// Settings clears the account's mark on credentialsUpdated.
AccountCredentialsAgent {
    id: root

    canCancelUpdate: true

    property string _number
    // Whether signal-register has said if the account is a linked device.
    property bool _known
    property bool _linked
    property var _pendingPage: null
    property string _progress
    property string _error
    // The QR code page is on top of the progress page.
    property bool _codeShown
    // Linked again, but the page stack was animating.
    property bool _finishPending

    function _fail(message) {
        _error = message.length > 0 ? message : qsTr("Linking failed")
        root.credentialsUpdateError(_error)
    }

    // The page stack ignores pushes while animating.
    function _push(component) {
        root._pendingPage = component
        _pushPending()
    }

    function _pushPending() {
        if (root._pendingPage === null || pageStack.busy)
            return
        var component = root._pendingPage
        root._pendingPage = null
        pageStack.animatorPush(component)
    }

    // The progress page under the QR code page shows how the link ended.
    function _showOutcome() {
        if (!_codeShown)
            return
        _codeShown = false
        pageStack.pop()
    }

    function _finish() {
        _finishPending = pageStack.busy
        if (_finishPending)
            return
        root.credentialsUpdated(root.accountId)
        root.goToEndDestination()
    }

    initialPage: Dialog {
        canAccept: root._known && root._linked
        acceptDestination: busyComponent
        onAccepted: {
            root._progress = qsTr("Connecting to Signal")
            root._error = ""
            register.relink(root._number)
        }

        Column {
            width: parent.width

            DialogHeader {
                acceptText: qsTr("Link")
            }

            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * x
                wrapMode: Text.Wrap
                color: Theme.highlightColor
                visible: root._known
                text: root._linked
                      ? qsTr("Signal on your other phone no longer has this phone as a linked device, "
                             + "so messages stop arriving here. Link again by scanning a code with that "
                             + "phone; the account and its messages stay.")
                      : qsTr("Signal no longer accepts this phone's registration of %1, for example "
                             + "because the number was registered on another phone. To use Signal here "
                             + "again, remove this account in Settings > Accounts and add it again.")
                        .arg(root._number)
            }
        }
    }

    Component {
        id: busyComponent

        SignalBusyPage {
            progress: root._progress
            error: root._error
            onCancelRequested: register.cancel()
        }
    }

    Component {
        id: linkCodeComponent

        SignalLinkCodePage {
            code: register.detail
            onCancelRequested: {
                root._codeShown = false
                if (register.registrationState === "qr")
                    register.cancel()
            }
        }
    }

    SignalRegister {
        id: register

        onRegistrationStateChanged: {
            if (registrationState === "connecting") {
                root._progress = qsTr("Connecting to Signal")
            } else if (registrationState === "qr") {
                root._codeShown = true
                root._push(linkCodeComponent)
            } else if (registrationState === "done") {
                root._showOutcome()
                root._progress = qsTr("Reconnecting")
                mcAccount.typedCall("Reconnect", [], root._finish, root._finish)
            } else if (registrationState === "failed") {
                root._showOutcome()
                root._fail(detail)
            }
        }
        onCallFailed: root._fail(message)
    }

    Connections {
        target: pageStack
        onBusyChanged: {
            root._pushPending()
            if (root._finishPending)
                root._finish()
        }
    }

    DBusInterface {
        id: mcAccount
        service: "org.freedesktop.Telepathy.AccountManager"
        path: Registration.accountPath(root.accountId)
        iface: "org.freedesktop.Telepathy.Account"
    }

    Account {
        identifier: root.accountId

        onStatusChanged: {
            if (status === Account.Initialized) {
                root._number = configurationValue(root.accountProvider.serviceNames[0],
                                                  "telepathy/param-account")
                register.isLinked(root._number, function (linked) {
                    root._linked = linked
                    root._known = true
                })
            }
        }
    }
}
