import QtQuick 2.0
import Sailfish.Silica 1.0
import Sailfish.WebView 1.0
import "SignalRegistration.js" as Registration

// Signal's registration captcha. Solving it redirects to signalcaptcha://<token>.
WebViewPage {
    id: root

    property bool _solved

    signal solved(string token)
    signal cancelled

    // Going back without solving the captcha abandons the registration.
    onPageContainerChanged: {
        if (pageContainer === null && !_solved)
            root.cancelled()
    }

    WebView {
        anchors.fill: parent
        active: true
        url: "https://signalcaptchas.org/registration/generate"

        onUrlChanged: {
            var token = Registration.captchaToken(String(url))
            if (token === null || root._solved)
                return
            root._solved = true
            root.solved(token)
            pageStack.pop()
        }
    }
}
