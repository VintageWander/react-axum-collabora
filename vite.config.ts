import { defineConfig } from "vite";
import react from "@vitejs/plugin-react-swc";
import generouted from "@generouted/react-router/plugin";
import path from "path";

// https://vite.dev/config/
export default defineConfig(() => {
  const certPath = process.env.TLS_CERT_PATH;
  const keyPath = process.env.TLS_KEY_PATH;

  if (certPath && keyPath) {
    return {
      plugins: [react(), generouted()],
      resolve: {
        alias: {
          "@": path.resolve(__dirname, "./src"),
        },
      },
      server: {
        host: true,
        port: 5173,
        strictPort: true,
        https: {
          cert: certPath,
          key: keyPath,
        },
      },
    };
  } else {
    return {
      plugins: [react(), generouted()],
      resolve: {
        alias: {
          "@": path.resolve(__dirname, "./src"),
        },
      },
      server: {
        host: true,
        port: 5173,
        strictPort: true,
      },
    };
  }
});
