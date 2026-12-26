import React, { useCallback, useEffect, useRef, useState } from "react";
import { ChevronLeft, ChevronRight } from "lucide-react";
import SidebarIconManifest from "../sidebar/SidebarIconManifest.tsx";
import { POPUPS } from "../popups/POPUPS.ts";
import { isLinux } from "../../utils/imagePreloader";
import { motion } from "framer-motion";

interface GameInfoItem {
  manifest_enabled: boolean;
  assets: { game_icon: string; game_background: string, game_live_background: string };
  filename: string;
  icon: string;
  display_name: string;
  biz: string;
}

interface ManifestsPanelProps {
  openPopup: POPUPS;
  manifestsOpenVisual: boolean;
  manifestsInitialLoading: boolean;
  gamesinfo: GameInfoItem[];
  manifestsPanelRef: React.RefObject<HTMLDivElement>;
  currentGame?: string;
  setCurrentGame: (id: string) => void;
  setOpenPopup: (p: POPUPS) => void;
  setDisplayName: (name: string) => void;
  setBackground: (src: string) => void;
  setCurrentInstall: (id: string) => void;
  setGameIcon: (src: string) => void;
  onRequestClose?: () => void;
  imageVersion?: number; // Used to force image re-load after network recovery
}

// Width of the scroll arrows (w-10)
const ARROW_WIDTH = 40;

const ManifestsPanel: React.FC<ManifestsPanelProps> = ({
  openPopup,
  manifestsOpenVisual,
  gamesinfo,
  manifestsPanelRef,
  currentGame,
  setCurrentGame,
  setOpenPopup,
  setDisplayName,
  setBackground,
  setCurrentInstall,
  setGameIcon,
  onRequestClose,
  imageVersion = 0,
}) => {
  // Close when clicking anywhere outside the manifests panel
  useEffect(() => {
    const handleDocMouseDown = (e: MouseEvent) => {
      if (!manifestsOpenVisual || openPopup !== POPUPS.NONE) return;
      // Ignore clicks on the sidebar toggle to avoid conflicting state flips
      const toggle = document.getElementById('sidebar_manifests_toggle');
      if (toggle && toggle.contains(e.target as Node)) return;
      const panel = manifestsPanelRef.current;
      if (!panel) return;
      if (!panel.contains(e.target as Node)) {
        onRequestClose?.();
      }
    };
    document.addEventListener('mousedown', handleDocMouseDown);
    return () => document.removeEventListener('mousedown', handleDocMouseDown);
  }, [manifestsOpenVisual, openPopup, manifestsPanelRef, onRequestClose]);

  const scrollRef = useRef<HTMLDivElement>(null);
  const [canScroll, setCanScroll] = useState({ left: false, right: false });

  const updateCanScroll = useCallback(() => {
    const el = scrollRef.current;
    if (!el) return;
    const left = el.scrollLeft > 1;
    const right = el.scrollLeft + el.clientWidth < el.scrollWidth - 1;
    setCanScroll((prev) => (prev.left === left && prev.right === right ? prev : { left, right }));
  }, []);

  // The room for the icons changes with the window and with the play stats next to them
  useEffect(() => {
    const el = scrollRef.current;
    if (!el) return;
    const observer = new ResizeObserver(updateCanScroll);
    observer.observe(el);
    return () => observer.disconnect();
  }, [updateCanScroll]);

  useEffect(updateCanScroll, [gamesinfo, updateCanScroll]);

  // Keep the selected game in view, clear of the arrows
  useEffect(() => {
    const el = scrollRef.current;
    if (!el || !manifestsOpenVisual || !currentGame) return;
    const icon = document.getElementById(currentGame);
    if (!icon || !el.contains(icon)) return;
    const view = el.getBoundingClientRect();
    const box = icon.getBoundingClientRect();
    if (box.left < view.left + ARROW_WIDTH) {
      el.scrollBy({ left: box.left - view.left - ARROW_WIDTH, behavior: "smooth" });
    } else if (box.right > view.right - ARROW_WIDTH) {
      el.scrollBy({ left: box.right - view.right + ARROW_WIDTH, behavior: "smooth" });
    }
  }, [currentGame, manifestsOpenVisual, gamesinfo.length]);

  // A regular mouse wheel only scrolls vertically, so move the row with it
  const handleWheel = (e: React.WheelEvent<HTMLDivElement>) => {
    if (Math.abs(e.deltaY) <= Math.abs(e.deltaX)) return;
    e.currentTarget.scrollLeft += e.deltaMode === WheelEvent.DOM_DELTA_LINE ? e.deltaY * 20 : e.deltaY;
  };

  const scrollByPage = (direction: 1 | -1) => {
    const el = scrollRef.current;
    if (!el) return;
    el.scrollBy({ left: direction * (el.clientWidth - 2 * ARROW_WIDTH), behavior: "smooth" });
  };

  const variantsContainer = {
    closed: {
      clipPath: "inset(0 100% 0 0)",
      opacity: 0,
      transition: {
        type: "spring",
        stiffness: 500,
        damping: 40,
        staggerChildren: 0.02,
        staggerDirection: -1
      }
    },
    open: {
      clipPath: "inset(0 0% 0 0)",
      opacity: 1,
      transition: {
        type: "spring",
        stiffness: 450,
        damping: 35,
        staggerChildren: 0.04,
        delayChildren: 0
      }
    },
    hidden: {
      opacity: 0,
      y: -10,
      pointerEvents: "none" as const, // explicitly cast to prevent type issues
    }
  };

  const variantsItem = {
    closed: { opacity: 0, x: -20, scale: 0.8 },
    open: {
      opacity: 1,
      x: 0,
      scale: 1,
      transition: { type: "spring", stiffness: 450, damping: 25 }
    }
  };

  // Determine the animation state
  let animationState = "closed";
  if (openPopup === POPUPS.NONE) {
    if (manifestsOpenVisual) {
      animationState = "open";
    }
  } else {
    // If a popup is open, we hide the panel entirely, similar to the original logic
    animationState = "hidden";
  }

  return (
    <motion.div
      ref={manifestsPanelRef}
      className="relative flex max-w-full rounded-2xl border border-white/10 bg-black/50 shadow-2xl overflow-hidden pointer-events-auto origin-left"
      initial="closed"
      animate={animationState}
      // @ts-ignore
      variants={variantsContainer}
    >
      {/* layoutScroll keeps the icons' layout animation from replaying the scroll offset */}
      <motion.div
        ref={scrollRef}
        layoutScroll
        onScroll={updateCanScroll}
        onWheel={handleWheel}
        className="flex flex-row items-center gap-1.5 min-w-0 overflow-x-auto px-3 py-2 scrollbar-none select-none"
      >
        {gamesinfo.map((game, _index) => {
          // Use dynamic background if available (skip on Linux), otherwise fall back to static
          // Using || handles undefined, null, and empty string cases
          let bg = (!isLinux && game.assets.game_live_background) || game.assets.game_background;

          return (
            <motion.div
              key={`${game.biz}-v${imageVersion}`}
              // @ts-ignore
              variants={variantsItem}
              className="flex-shrink-0"
              layout
            >
              <SidebarIconManifest
                variant="floating"
                sizeClass="w-12 h-12"
                popup={openPopup}
                icon={game.assets.game_icon}
                background={bg}
                name={game.display_name}
                enabled={game.manifest_enabled}
                id={game.biz}
                currentGame={currentGame}
                setCurrentGame={setCurrentGame}
                setOpenPopup={setOpenPopup}
                setDisplayName={setDisplayName}
                setBackground={setBackground}
                setCurrentInstall={setCurrentInstall}
                setGameIcon={setGameIcon}
              />
            </motion.div>
          )
        })}
      </motion.div>

      {canScroll.left && (
        <button
          type="button"
          tabIndex={-1}
          aria-hidden
          onClick={() => scrollByPage(-1)}
          className="absolute top-0 left-0 h-full w-10 flex items-center justify-start pl-1.5 text-white/70 hover:text-white bg-gradient-to-r from-black/90 via-black/60 to-transparent"
        >
          <ChevronLeft className="w-5 h-5" />
        </button>
      )}
      {canScroll.right && (
        <button
          type="button"
          tabIndex={-1}
          aria-hidden
          onClick={() => scrollByPage(1)}
          className="absolute top-0 right-0 h-full w-10 flex items-center justify-end pr-1.5 text-white/70 hover:text-white bg-gradient-to-l from-black/90 via-black/60 to-transparent"
        >
          <ChevronRight className="w-5 h-5" />
        </button>
      )}
    </motion.div>
  );
};

export default ManifestsPanel;
