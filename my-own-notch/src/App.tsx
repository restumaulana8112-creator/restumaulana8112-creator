import { useState } from "react";
import "./App.css";

function App() {
  const [isExpanded, setIsExpanded] = useState<boolean>(false);

  return (
    <div className="notch-container">
      <div 
        onMouseEnter={() => setIsExpanded(true)}
        onMouseLeave={() => setIsExpanded(false)}
        className={`notch-box ${isExpanded ? "expanded" : ""}`}
      >
        <div className="notch-inner">
          <span className="notch-title">My Notch App</span>
          
          {isExpanded && (
            <div className="notch-content">
              ✨ Panel interaktif siap dikembangkan!
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

export default App;