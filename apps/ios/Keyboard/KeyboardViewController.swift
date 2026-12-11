import SwiftUI
import UIKit

/// The Epos polytonic keyboard extension: a SwiftUI keyboard hosted in the
/// system input view. It needs no full access and sends nothing anywhere.
final class KeyboardViewController: UIInputViewController {
    private var host: UIHostingController<KeyboardView>?

    override func viewDidLoad() {
        super.viewDidLoad()
        let view = KeyboardView(
            actions: KeyboardActions(
                insert: { [weak self] in self?.insert($0) },
                mark: { [weak self] in self?.mark($0) },
                delete: { [weak self] in self?.textDocumentProxy.deleteBackward() },
                nextKeyboard: { [weak self] in self?.advanceToNextInputMode() },
                needsGlobe: { [weak self] in self?.needsInputModeSwitchKey ?? true }))
        let host = UIHostingController(rootView: view)
        host.view.backgroundColor = .clear
        host.view.translatesAutoresizingMaskIntoConstraints = false
        addChild(host)
        self.view.addSubview(host.view)
        NSLayoutConstraint.activate([
            host.view.leadingAnchor.constraint(equalTo: self.view.leadingAnchor),
            host.view.trailingAnchor.constraint(equalTo: self.view.trailingAnchor),
            host.view.topAnchor.constraint(equalTo: self.view.topAnchor),
            host.view.bottomAnchor.constraint(equalTo: self.view.bottomAnchor),
        ])
        host.didMove(toParent: self)
        self.host = host
    }

    private var previous: Character? {
        textDocumentProxy.documentContextBeforeInput?.last
    }

    private func insert(_ text: String) {
        if let first = text.first, let sigma = GreekComposer.finalSigma(before: first, previous: previous) {
            textDocumentProxy.deleteBackward()
            textDocumentProxy.insertText(String(sigma))
        }
        textDocumentProxy.insertText(text)
    }

    /// Apply a diacritic to the letter before the cursor.
    private func mark(_ d: Diacritic) {
        guard let p = previous, let c = GreekComposer.apply(d, to: p) else {
            UIDevice.current.playInputClick()
            return
        }
        textDocumentProxy.deleteBackward()
        textDocumentProxy.insertText(String(c))
    }
}
