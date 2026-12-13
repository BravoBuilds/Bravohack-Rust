# BRAVOHACK-Rust

Lua-only UI base imported from [BravoHack](https://github.com/BravoBuilds/BravoHack).

`Main.txt` contains the Roblox Luau interface, not a Rust desktop application. It recreates the original license screen, purple theme, B logo, sidebar, all 17 empty tabs, tab search, clock and license countdown. RightShift opens or closes the menu after authorization.

No gameplay controllers, memory access, injection mechanisms, automatic gameplay inputs or feature scripts are included. The script is intended for authorized Roblox client-side UI testing. The license client requires an environment providing the same HTTP and local file APIs as the original.

## License

Uses the original HTTPS Cloudflare Worker. Existing installation-bound keys can be reused when the environment shares the original `BravoHack/installation.id` file. Legacy account-bound keys retain the original server behavior. The updated Worker must be deployed for installation-bound claims. Remember Key is optional and stores the key locally in plaintext at `BravoHack/RustUI/remembered.key`. Keep your installation ID private.

The repository does not include or deploy a separate license server.

## File

- `Main.txt` — standalone Luau interface and license client.
