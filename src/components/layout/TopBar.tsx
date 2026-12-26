import React from "react";

interface TopBarProps {
  /** Takes the room the end content leaves free, and never goes under it. */
  children: React.ReactNode;
  /** Keeps its own width on the right. */
  end?: React.ReactNode;
}

const TopBar: React.FC<TopBarProps> = ({ children, end }) => (
  <div className="absolute top-0 left-16 right-0 z-20 flex items-start gap-4 pl-3 pt-2 pr-6 pointer-events-none">
    <div className="flex flex-1 min-w-0">{children}</div>
    {end}
  </div>
);

export default TopBar;
