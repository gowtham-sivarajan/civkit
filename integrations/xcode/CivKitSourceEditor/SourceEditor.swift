import Foundation
import XcodeKit

final class SourceEditorExtension: NSObject, XCSourceEditorExtension {}

final class SourceEditorCommand: NSObject, XCSourceEditorCommand {
    func perform(
        with invocation: XCSourceEditorCommandInvocation,
        completionHandler: @escaping (Error?) -> Void
    ) {
        let resource: String
        switch invocation.commandIdentifier {
        case "com.civkit.xcode.editor.import": resource = "import_civkit"
        case "com.civkit.xcode.editor.earthwork": resource = "earthwork"
        case "com.civkit.xcode.editor.drawing": resource = "drawing_review"
        default:
            completionHandler(failure("Unknown CivKit command."))
            return
        }

        let buffer = invocation.buffer
        guard ["public.python-script", "public.python", "public.plain-text"].contains(buffer.contentUTI) else {
            completionHandler(failure("Open a Python source file before inserting a CivKit snippet."))
            return
        }
        guard let selection = buffer.selections.firstObject as? XCSourceTextRange,
              let template = Bundle(for: Self.self).url(forResource: resource, withExtension: "py"),
              let source = try? String(contentsOf: template, encoding: .utf8)
        else {
            completionHandler(failure("CivKit could not read the source selection or snippet."))
            return
        }
        let index = min(selection.start.line, buffer.lines.count)
        let newline = buffer.completeBuffer.contains("\r\n") ? "\r\n" : "\n"
        let snippet = source.replacingOccurrences(of: "\r\n", with: "\n")
            .trimmingCharacters(in: .newlines)
            .components(separatedBy: "\n")
            .map { $0 + newline }
        if index == buffer.lines.count, index > 0,
           let last = buffer.lines.lastObject as? String, !last.hasSuffix("\n") {
            buffer.lines[index - 1] = last + newline
        }
        buffer.lines.insert(snippet, at: IndexSet(integersIn: index ..< index + snippet.count))
        let cursor = XCSourceTextPosition(line: index, column: 0)
        buffer.selections.setArray([XCSourceTextRange(start: cursor, end: cursor)])
        completionHandler(nil)
    }

    private func failure(_ message: String) -> NSError {
        NSError(domain: "com.civkit.xcode.editor", code: 1, userInfo: [NSLocalizedDescriptionKey: message])
    }
}
