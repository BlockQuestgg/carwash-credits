import "./wallet-bridge";
import init, { start_app } from "../pkg/carwash_client";

async function main() {
  try {
    await init();
    start_app();
  } catch (e) {
    console.error("Failed to initialize WASM app:", e);
    const app = document.getElementById("app");
    if (app) {
      app.innerHTML =
        "<p style='color:red;padding:2rem;'>Failed to load CarWash client. Check the console for details.</p>";
    }
  }
}

main();
