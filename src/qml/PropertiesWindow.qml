import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import services_gui

Dialog {
    required property int row
    property var unit: Backend.get_unit(row)

    title: qsTr("%1 (%2) Properties").arg(unit.name).arg(unit.description)
    standardButtons: Dialog.Close
    popupType: Popup.Window

    onClosed: destroy()

    ColumnLayout {
        Label { text: qsTr("Load state: %1").arg(unit.load_state) }
        Label { text: qsTr("Active state: %1").arg(unit.active_state) }
        Label { text: qsTr("Sub state: %1").arg(unit.sub_state); bottomPadding: 16 }

        RowLayout {
            Button {
                text: qsTr("Start")
                enabled: Backend.can_start(row)
                onClicked: Backend.start_unit(row)
            }
            Button {
                text: qsTr("Stop")
                enabled: Backend.can_stop(row)
                onClicked: Backend.stop_unit(row)
            }
            Button {
                text: qsTr("Restart")
                onClicked: Backend.restart_unit(row)
            }
        }
    }
}
