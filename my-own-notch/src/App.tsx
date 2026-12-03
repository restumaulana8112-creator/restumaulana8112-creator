import { useEffect } from "react";
import { getCurrentWindow, LogicalPosition } from "@tauri-apps/api/window";
import "./App.css";

function App() {
  useEffect(() => {
    const setWindowPosition = async () => {
      try {
        const win = getCurrentWindow();
        
        // Posisikan koordinat X (misalnya 810 agar di tengah layar 1920px) dan Y di 0 (paling atas)
        await win.setPosition(new LogicalPosition(810, 0));
      } catch (err) {
        console.error("Gagal memposisikan jendela:", err);
      }
    };

    setWindowPosition();
  }, []);

  return (
    <div className="notch-box">
      My Notch App
    </div>
  );
}

export default App;