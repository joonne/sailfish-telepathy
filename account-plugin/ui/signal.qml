import QtQuick 2.0
import Sailfish.Silica 1.0
import Sailfish.Accounts 1.0
import com.jolla.settings.accounts 1.0
import "SignalRegistration.js" as Registration

// Registers this device for Signal, or links it to Signal on another phone,
// first, then creates the account, so a failed attempt leaves nothing behind.
AccountCreationAgent {
    id: root

    property bool _configured
    property string _phone
    // The QR code page is on top of the progress page.
    property bool _codeShown
    // The account is ready, but the page stack was animating.
    property bool _finishPending
    property var _pendingPage: null
    property string _progress
    property string _error

    function _fail(message) {
        _error = message.length > 0 ? message : qsTr("Registration failed")
        root.accountCreationError(_error)
    }

    // The progress page under the QR code page shows how the link ended.
    function _showOutcome() {
        if (!_codeShown)
            return
        _codeShown = false
        pageStack.pop()
    }

    // The page stack ignores moves while animating, and the account can be
    // ready while a page is still opening or closing.
    function _finish() {
        _finishPending = pageStack.busy
        if (!_finishPending)
            goToEndDestination()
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
            if (useBox.currentIndex === 1)
                register.link(root._phone)
            else
                register.start(root._phone)
        }

        Column {
            width: parent.width

            DialogHeader {
                acceptText: useBox.currentIndex === 1 ? qsTr("Link") : qsTr("Register")
            }

            ComboBox {
                id: useBox
                label: qsTr("Use Signal")
                menu: ContextMenu {
                    MenuItem { text: qsTr("only on this phone") }
                    MenuItem { text: qsTr("linked to my other phone") }
                }
            }

            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * x
                wrapMode: Text.Wrap
                color: Theme.highlightColor
                text: useBox.currentIndex === 1
                      ? qsTr("Signal stays on your other phone, and this device is linked to it, like "
                             + "Signal Desktop. You scan a code with that phone; its message history "
                             + "is not moved here.")
                      : qsTr("Signal will send a registration code by SMS. This device becomes your "
                             + "Signal phone: Signal stops working on any other phone using this number, "
                             + "and its message history is not moved here. To keep Signal on that "
                             + "phone, link to it instead.")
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
            } else if (registrationState === "qr") {
                root._codeShown = true
                root._push(linkCodeComponent)
            } else if (registrationState === "done") {
                root._showOutcome()
                root._progress = qsTr("Creating account")
                root.accountManager.createAccount(root.accountProvider.name)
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
                root._finish()
            } else if (status === Account.Error) {
                root._fail(errorMessage)
            }
        }
    }
}
