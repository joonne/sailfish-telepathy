import QtQuick 2.0
import Sailfish.Silica 1.0

// Progress of the registration; shows the error when it fails.
Page {
    id: root

    property string progress
    property string error

    signal cancelRequested

    // Going back from this page abandons the registration.
    onPageContainerChanged: {
        if (pageContainer === null && error.length === 0)
            root.cancelRequested()
    }

    BusyIndicator {
        id: indicator
        anchors.centerIn: parent
        size: BusyIndicatorSize.Large
        running: root.error.length === 0
    }

    Label {
        anchors {
            top: indicator.bottom
            topMargin: Theme.paddingLarge
            left: parent.left
            right: parent.right
            margins: Theme.horizontalPageMargin
        }
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        color: root.error.length > 0 ? Theme.errorColor : Theme.highlightColor
        text: root.error.length > 0 ? root.error : root.progress
    }
}
