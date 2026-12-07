import QtQuick 2.0
import Sailfish.Silica 1.0
import Sailfish.WebView 1.0
import "SignalRegistration.js" as Registration

// Signal's registration captcha. Solving it redirects to signalcaptcha://<token>,
// which Gecko cannot open: it shows an error page for that address instead.
WebViewPage {
    id: root

    property bool _solved
    property bool _leaving

    signal solved(string token)
    signal cancelled

    // Going back without solving the captcha abandons the registration.
    onPageContainerChanged: {
        if (pageContainer === null && !_solved)
            root.cancelled()
    }

    function _accept(token) {
        if (token === null || root._solved)
            return
        root._solved = true
        root.solved(token)
        root._leave()
    }

    // The page stack ignores a pop while a page is still sliding in, as when
    // the captcha passes at once; then leave once it settles.
    function _leave() {
        root._leaving = pageStack.busy
        if (!root._leaving)
            if (pageStack.currentPage === root)
                pageStack.pop()
    }

    Connections {
        target: pageStack
        onBusyChanged: {
            if (root._leaving && !pageStack.busy)
                root._leave()
        }
    }

    WebView {
        // Runs in the page's content process: reports each error page's address.
        readonly property string _errorPageReporter:
            "addEventListener('DOMContentLoaded', function (event) {" +
            "  var uri = event.originalTarget.documentURI;" +
            "  if (uri && uri.indexOf('about:neterror?') === 0)" +
            "    sendAsyncMessage('signal:errorpage', { uri: uri });" +
            "}, true);"

        anchors.fill: parent
        active: true
        url: "https://signalcaptchas.org/registration/generate"

        onViewInitialized: {
            addMessageListener("signal:errorpage")
            loadFrameScript("data:," + encodeURIComponent(_errorPageReporter))
        }
        onRecvAsyncMessage: {
            if (message === "signal:errorpage")
                root._accept(Registration.captchaFromErrorPage(data.uri))
        }
        onUrlChanged: root._accept(Registration.captchaToken(String(url)))
    }
}
