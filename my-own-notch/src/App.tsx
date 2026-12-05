import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

function App() {
  const [isExpanded, setIsExpanded] = useState<boolean>(false);

  const handleMouseEnter = () => {
    setIsExpanded(true);
    // Panggil fungsi Rust untuk memperbesar window
    invoke("resize_window", { expanded: true });
  };

  const handleMouseLeave = () => {
    setIsExpanded(false);
    // Panggil fungsi Rust untuk mengecilkan kembali window
    invoke("resize_window", { expanded: false });
  };

  return (
    <div className="notch-container">
      <div 
        onMouseEnter={handleMouseEnter}
        onMouseLeave={handleMouseLeave}
        className={`notch-box ${isExpanded ? "expanded" : ""}`}
      >
        <div className="notch-inner">
          <span className="notch-title">My Notch App</span>
          
          {isExpanded && (
            <div className="notch-content">
              ✨ Panel Berhasil Membesar!
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

export default App;