import SwiftUI

@main
struct CivKitEditorApp: App {
    var body: some Scene {
        WindowGroup("CivKit for Xcode") {
            VStack(alignment: .leading, spacing: 14) {
                Text("CivKit for Xcode")
                    .font(.system(.title, design: .monospaced))
                    .foregroundStyle(Color(red: 0.66, green: 0.98, blue: 0.53))
                Text("Enable CivKit in System Settings under Xcode Source Editor extensions.")
                Text("In Xcode, open a Python file and choose a snippet from Editor → CivKit. Run the script with a local Python interpreter that has the CivKit wheel installed.")
                    .foregroundStyle(.secondary)
            }
            .padding(28)
            .frame(minWidth: 420, idealWidth: 490, minHeight: 180)
            .background(.black)
            .preferredColorScheme(.dark)
        }
    }
}
