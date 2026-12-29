# Puts Homebrew's rustup on PATH, so `cargo` is found.
# Source it, don't run it:  source scripts/env.sh

if [ -d /opt/homebrew/opt/rustup/bin ]; then
    case ":$PATH:" in
        *:/opt/homebrew/opt/rustup/bin:*) ;;
        *) export PATH="/opt/homebrew/opt/rustup/bin:$PATH" ;;
    esac
fi
