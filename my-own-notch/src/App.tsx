import { useState } from "react";
import "./App.css";

function App() {
  const [isExpanded, setIsExpanded] = useState<boolean>(false);

  return (
    <div className="notch-container">
      {/* Notch yang mendeteksi saat kursor menyentuh (hover) */}
      <div 
        onMouseEnter={() => setIsExpanded(true)}
        onMouseLeave={() => setIsExpanded(false)}
        className={`notch-box ${isExpanded ? "expanded" : ""}`}
      >
        <span className="notch-title">My Notch App</span>
        
        {/* Konten tambahan ini hanya akan muncul saat notch melebar */}
        {isExpanded && (
          <div className="notch-content">
            ✨ Panel interaktif siap dikembangkan!
          </div>
        )}
      </div>
    </div>
  );
}

export default App;