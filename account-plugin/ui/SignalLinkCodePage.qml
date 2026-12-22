import QtQuick 2.0
import Sailfish.Silica 1.0
import "SignalRegistration.js" as Registration

// Shows signal-register's link as a QR code for Signal on the other phone
// to scan.
Page {
    id: root

    // The QR code as signal-register gives it: rows of 1 and 0.
    property string code

    signal cancelRequested

    readonly property var _modules: Registration.qrModules(code)

    // Going back from this page abandons the link; a page pushed on top
    // (the progress once scanned) does not.
    onPageContainerChanged: {
        if (pageContainer === null)
            root.cancelRequested()
    }

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height + Theme.paddingLarge

        Column {
            id: column
            width: parent.width
            spacing: Theme.paddingLarge

            PageHeader {
                title: qsTr("Link to Signal")
            }

            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * x
                wrapMode: Text.Wrap
                color: Theme.highlightColor
                text: qsTr("In Signal on your phone, open Settings > Linked devices, tap Link a new "
                           + "device and scan this code.")
            }

            Canvas {
                id: canvas

                // A QR code is dark on light, with a light border of four modules.
                readonly property int quiet: 4
                readonly property var modules: root._modules

                anchors.horizontalCenter: parent.horizontalCenter
                width: Math.min(parent.width - 2 * Theme.horizontalPageMargin, Theme.itemSizeHuge * 3)
                height: width
                visible: modules !== null

                onModulesChanged: requestPaint()
                onPaint: {
                    var ctx = getContext("2d")
                    var modules = canvas.modules
                    ctx.fillStyle = "white"
                    ctx.fillRect(0, 0, width, height)
                    if (modules === null)
                        return
                    var cell = Math.floor(width / (modules.size + 2 * quiet))
                    var offset = Math.floor((width - cell * modules.size) / 2)
                    ctx.fillStyle = "black"
                    for (var y = 0; y < modules.size; ++y) {
                        for (var x = 0; x < modules.size; ++x) {
                            if (modules.dark[y][x])
                                ctx.fillRect(offset + x * cell, offset + y * cell, cell, cell)
                        }
                    }
                }
            }

            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * x
                wrapMode: Text.Wrap
                font.pixelSize: Theme.fontSizeSmall
                color: Theme.secondaryHighlightColor
                text: qsTr("Signal on that phone must use the number you entered. Keep that phone: "
                           + "this device stays linked to it.")
            }
        }
    }
}
