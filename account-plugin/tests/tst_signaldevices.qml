import QtQuick 2.0
import QtTest 1.0
import "../ui/SignalDevices.js" as Devices

TestCase {
    name: "SignalDevices"

    function device(id, name, created) {
        return { "id": id, "name": name, "created": created, "lastSeen": created }
    }

    // The phone itself, the primary, is device 1: the page lists the others,
    // oldest link first.
    function test_linked_devices_are_the_others_in_the_order_linked() {
        var linked = Devices.linked([device(3, "Laptop", 300), device(1, "", 100),
                                     device(2, "Signal Desktop", 200)])

        compare(linked.map(function (d) { return d.id }), [2, 3])
    }

    function test_unnamed_devices_get_a_fallback() {
        compare(Devices.displayName(device(2, "", 0), "Unnamed device"), "Unnamed device")
        compare(Devices.displayName(device(2, "Signal Desktop", 0), "Unnamed device"), "Signal Desktop")
    }

    // Signal Desktop's QR code; the camera reads other codes too.
    function test_only_device_links_are_linked() {
        verify(Devices.isDeviceLink("sgnl://linkdevice?uuid=YWJj&pub_key=BQ%2Bkey"))
        verify(!Devices.isDeviceLink("sgnl://linkdevice?uuid=YWJj"))
        verify(!Devices.isDeviceLink("https://signal.org/linkdevice?uuid=a&pub_key=b"))
        verify(!Devices.isDeviceLink("WIFI:S:home;T:WPA;P:secret;;"))
        verify(!Devices.isDeviceLink(""))
    }
}
