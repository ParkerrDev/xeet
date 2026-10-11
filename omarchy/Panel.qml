import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import QtQuick
import qs.Commons
import qs.Ui

// A box to post to X from wherever you are.
//
//   omarchy-shell shell toggle xeet        Super+Shift+Alt+X
//
// Type, press Enter, and `xeet post` sends it. Shift+Enter adds a line. Esc
// closes and keeps what was typed for next time. When xeet fails (no keys set
// up yet, the post refused) what it said is shown under the text, and the
// text stays.
Item {
  id: root

  property var shell: null
  property var manifest: null

  readonly property string xeet: Quickshell.env("HOME") + "/.local/bin/xeet"
  // What a standard account may post. A longer one is not stopped here: X
  // decides, since some accounts may post more.
  readonly property int limit: 280

  property bool opened: false
  property bool busy: false
  property string problem: ""

  // Shares the [menu] surface tokens, as Omarchy's own pickers do.
  property color background: Color.menu.background
  property color foreground: Color.menu.text
  property color border: Color.menu.border
  property var borderSpec: Border.surfaceSpec("menu", "border", border, Math.max(1, Style.space(2)))
  property color scrim: Color.menu.scrim
  readonly property int cornerRadius: Style.cornerRadius
  property string fontFamily: Style.font.menuFamily
  // A theme may give panels no padding of their own (lists pad their rows
  // instead), and text against the border reads badly.
  property int contentMargin: Math.max(Style.spacing.panelPadding, Style.spacing.rowPaddingX, Style.spacing.md)
  property int cardWidth: Math.min(Style.space(520), panel.width - Style.gapsOut * 2)

  function open(payloadJson) {
    root.problem = ""
    root.opened = true
    Qt.callLater(function() {
      input.forceActiveFocus()
      input.cursorPosition = input.length
    })
  }

  function close() {
    root.opened = false
  }

  function dismiss() {
    root.close()
    if (root.shell && typeof root.shell.hide === "function")
      root.shell.hide((root.manifest && root.manifest.id) || "xeet")
  }

  function toggle() {
    if (root.opened) root.dismiss()
    else root.open("{}")
  }

  function post() {
    var text = input.text.trim()
    if (!text || root.busy) return
    root.problem = ""
    root.busy = true
    // An argument list, never a shell: the text is one argument whatever is
    // in it, and "--" keeps a leading dash from being read as an option.
    poster.command = [root.xeet, "post", "--", text]
    poster.running = true
  }

  // The first thing xeet said that is worth showing.
  function firstLine(text) {
    var lines = String(text || "").split("\n")
    for (var i = 0; i < lines.length; i++) {
      var line = lines[i].trim()
      if (line) return line.replace(/^Error:\s*/, "")
    }
    return ""
  }

  Process {
    id: poster
    environment: ({ "NO_COLOR": "1" })
    stdout: StdioCollector { id: said }
    stderr: StdioCollector { id: complained }
    onExited: function(exitCode, exitStatus) {
      root.busy = false
      if (exitCode === 0) {
        root.problem = ""
        input.text = ""
        root.dismiss()
        return
      }
      root.problem = root.firstLine(complained.text) || root.firstLine(said.text)
        || ("xeet stopped with status " + exitCode)
    }
    // It never started: the program is not there.
    onRunningChanged: {
      if (!running && root.busy) {
        root.busy = false
        root.problem = "xeet did not run. It belongs at " + root.xeet
      }
    }
  }

  PanelWindow {
    id: panel
    visible: root.opened
    anchors { top: true; bottom: true; left: true; right: true }
    color: "transparent"
    WlrLayershell.namespace: "omarchy-menu"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive
    exclusionMode: ExclusionMode.Ignore

    Rectangle {
      anchors.fill: parent
      color: root.scrim
    }

    MouseArea {
      anchors.fill: parent
      onClicked: root.dismiss()
    }

    BorderSurface {
      id: card
      width: root.cardWidth
      height: column.implicitHeight + card.contentTopInset + card.contentBottomInset
      radius: root.cornerRadius
      anchors.centerIn: parent
      color: root.background
      borderSpec: root.borderSpec
      padding: root.contentMargin

      MouseArea { anchors.fill: parent; onClicked: input.forceActiveFocus() }

      Column {
        id: column
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.topMargin: card.contentTopInset
        anchors.leftMargin: card.contentLeftInset
        anchors.rightMargin: card.contentRightInset
        spacing: Style.spacing.md

        Item {
          width: parent.width
          height: Style.font.title + Style.spacing.xs * 2

          Text {
            textFormat: Text.PlainText
            anchors.left: parent.left
            anchors.verticalCenter: parent.verticalCenter
            text: "Post to X"
            color: root.foreground
            font.family: root.fontFamily
            font.pixelSize: Style.font.title
          }

          Text {
            textFormat: Text.PlainText
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            text: input.length + " / " + root.limit
            color: input.length > root.limit ? Color.urgent : root.foreground
            opacity: input.length > root.limit ? 1 : 0.6
            font.family: root.fontFamily
            font.pixelSize: Style.font.body
          }
        }

        Rectangle {
          width: parent.width
          height: Style.spacing.hairline
          color: root.border
          opacity: 0.5
        }

        Item {
          width: parent.width
          height: Math.max(Style.space(96), input.contentHeight)

          TextEdit {
            id: input
            anchors.fill: parent
            focus: true
            readOnly: root.busy
            wrapMode: TextEdit.Wrap
            textFormat: TextEdit.PlainText
            selectByMouse: true
            color: root.foreground
            selectionColor: Color.menu.selectedBackground
            selectedTextColor: Color.menu.selectedText
            font.family: root.fontFamily
            font.pixelSize: Style.font.heading

            Keys.onPressed: function(event) {
              var enter = event.key === Qt.Key_Return || event.key === Qt.Key_Enter
              if (event.key === Qt.Key_Escape) {
                root.dismiss()
                event.accepted = true
              } else if (enter && (event.modifiers & Qt.ShiftModifier)) {
                // A plain newline: the text field's own Shift+Enter puts in a
                // separator character that X would show as a box.
                input.insert(input.cursorPosition, "\n")
                event.accepted = true
              } else if (enter) {
                root.post()
                event.accepted = true
              }
            }
          }

          Text {
            textFormat: Text.PlainText
            visible: input.length === 0
            text: "What is happening?"
            color: root.foreground
            opacity: 0.4
            font.family: root.fontFamily
            font.pixelSize: Style.font.heading
          }
        }

        Text {
          textFormat: Text.PlainText
          width: parent.width
          wrapMode: Text.Wrap
          text: root.busy ? "Posting"
            : root.problem ? root.problem
            : "Enter posts. Shift+Enter adds a line. Esc closes."
          color: root.problem && !root.busy ? Color.urgent : root.foreground
          opacity: root.problem && !root.busy ? 1 : 0.5
          font.family: root.fontFamily
          font.pixelSize: Style.font.body
        }
      }
    }
  }
}
