import QtQuick 2.0
import QtMultimedia 5.6
import Sailfish.Silica 1.0
import Amber.QrFilter 1.0
import "SignalDevices.js" as Devices

// Links a device, such as Signal Desktop, by the QR code it shows: the
// camera reads it with Jolla's QR filter, as the Camera app does.
Page {
    id: root

    // The account's SignalDevices client.
    property var devices
    // scanning, linking, linked or failed
    property string phase: "scanning"

    function _read(text) {
        if (root.phase !== "scanning" || !Devices.isDeviceLink(text))
            return
        root.phase = "linking"
        root.devices.link(text)
    }

    function _scanAgain() {
        qrFilter.clearResult()
        root.phase = "scanning"
    }

    Connections {
        target: root.devices
        onLinkFinished: {
            if (root.phase === "linking")
                root.phase = linked ? "linked" : "failed"
        }
    }

    Camera {
        id: camera
        position: Camera.BackFace
        captureMode: Camera.CaptureViewfinder
        cameraState: root.status === PageStatus.Active && root.phase === "scanning"
                     ? Camera.ActiveState : Camera.LoadedState
        focus.focusMode: Camera.FocusContinuous
    }

    QrFilter {
        id: qrFilter
        active: root.phase === "scanning"
        onResultChanged: root._read(result)
    }

    PageHeader {
        id: header
        title: qsTr("Link a device")
    }

    VideoOutput {
        id: viewfinder
        anchors {
            top: header.bottom
            left: parent.left
            right: parent.right
            margins: Theme.horizontalPageMargin
        }
        height: width
        source: camera
        filters: [qrFilter]
        fillMode: VideoOutput.PreserveAspectCrop
        visible: root.phase === "scanning"
    }

    BusyIndicator {
        anchors.centerIn: viewfinder
        size: BusyIndicatorSize.Large
        running: root.phase === "linking"
    }

    Label {
        id: message
        anchors {
            top: viewfinder.bottom
            topMargin: Theme.paddingLarge
            left: parent.left
            right: parent.right
            margins: Theme.horizontalPageMargin
        }
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        color: root.phase === "failed" ? Theme.errorColor : Theme.highlightColor
        text: {
            switch (root.phase) {
            case "linking": return qsTr("Linking…")
            case "linked": return qsTr("Linked. The device now finishes setting up.")
            case "failed": return qsTr("Could not link the device. Check that the account is connected and show a fresh QR code.")
            default: return qsTr("In Signal Desktop, choose to link to a phone, then point the camera at the QR code it shows.")
            }
        }
    }

    Button {
        anchors {
            top: message.bottom
            topMargin: Theme.paddingLarge
            horizontalCenter: parent.horizontalCenter
        }
        visible: root.phase === "failed" || root.phase === "linked"
        text: root.phase === "failed" ? qsTr("Try again") : qsTr("Done")
        onClicked: root.phase === "failed" ? root._scanAgain() : pageStack.pop()
    }
}
