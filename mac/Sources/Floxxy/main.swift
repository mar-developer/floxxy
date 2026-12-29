import FloxxyCore
import FloxxyKit

// The only line that says which core the app runs on.
FloxxyApp.run(core: RustSim.self, arguments: Array(CommandLine.arguments.dropFirst()))
