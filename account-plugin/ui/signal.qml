import QtQuick 2.0
import Sailfish.Silica 1.0
import Sailfish.Accounts 1.0
import com.jolla.settings.accounts 1.0
import "SignalRegistration.js" as Registration

// Registers this device for Signal first, then creates the account, so a
// failed registration leaves nothing behind.
AccountCreationAgent {
    id: root

    property bool _configured
    property string _phone
    property var _pendingPage: null
    property string _progress
    property string _error

    function _fail(message) {
        _error = message.length > 0 ? message : qsTr("Registration failed")
        root.accountCreationError(_error)
    }

    // The page stack ignores pushes while animating, and the next step often
    // arrives while the previous page is still closing.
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

    initialPage: Dialog {
        id: phoneDialog

        canAccept: Registration.parsePhone(phoneField.text) !== null
        acceptDestination: busyComponent
        onAccepted: {
            root._phone = Registration.parsePhone(phoneField.text)
            root._progress = qsTr("Connecting to Signal")
            root._error = ""
            register.start(root._phone)
        }

        Column {
            width: parent.width

            DialogHeader {
                acceptText: qsTr("Register")
            }

            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * x
                wrapMode: Text.Wrap
                color: Theme.highlightColor
                text: qsTr("Signal will send a registration code by SMS. This device becomes your "
                           + "Signal phone: Signal stops working on any other phone using this number, "
                           + "and its message history is not moved here.")
            }

            TextField {
                id: phoneField
                width: parent.width
                label: qsTr("Phone number with country code")
                placeholderText: "+358 40 123 4567"
                inputMethodHints: Qt.ImhDialableCharactersOnly
                EnterKey.enabled: phoneDialog.canAccept
                EnterKey.iconSource: "image://theme/icon-m-enter-accept"
                EnterKey.onClicked: phoneDialog.accept()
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
        id: captchaComponent

        SignalCaptchaPage {
            onSolved: {
                root._progress = qsTr("Requesting the registration code")
                register.submit(token)
            }
            onCancelled: register.cancel()
        }
    }

    Component {
        id: codeComponent

        SignalCodeDialog {
            onAccepted: {
                root._progress = qsTr("Registering")
                register.submit(value)
            }
            onRejected: register.cancel()
        }
    }

    Component {
        id: unlockComponent

        SignalUnlockDialog {
            message: register.detail
            onAccepted: {
                root._progress = qsTr("Unlocking with the PIN")
                register.submit(value)
            }
            onRejected: register.cancel()
        }
    }

    SignalRegister {
        id: register

        onRegistrationStateChanged: {
            if (registrationState === "connecting") {
                root._progress = qsTr("Connecting to Signal")
            } else if (registrationState === "captcha") {
                root._push(captchaComponent)
            } else if (registrationState === "code") {
                root._push(codeComponent)
            } else if (registrationState === "pin") {
                root._push(unlockComponent)
            } else if (registrationState === "done") {
                root._progress = qsTr("Creating account")
                root.accountManager.createAccount(root.accountProvider.name)
            } else if (registrationState === "failed") {
                root._fail(detail)
            }
        }
        onCallFailed: root._fail(message)
    }

    Connections {
        target: pageStack
        onBusyChanged: root._pushPending()
    }

    Connections {
        target: root.accountManager
        onAccountCreated: {
            if (providerName === root.accountProvider.name)
                newAccount.identifier = accountId
        }
        onAccountCreationFailed: root._fail(message)
    }

    Account {
        id: newAccount

        onStatusChanged: {
            if (status === Account.Initialized && !root._configured) {
                var service = root.accountProvider.serviceNames[0]
                root._configured = true
                displayName = root._phone
                setConfigurationValue(service, "telepathy/param-account", root._phone)
                enableWithService(service)
                enabled = true
                sync()
            } else if (status === Account.Synced && root._configured) {
                root.accountCreated(identifier)
                root.goToEndDestination()
            } else if (status === Account.Error) {
                root._fail(errorMessage)
            }
        }
    }
}
