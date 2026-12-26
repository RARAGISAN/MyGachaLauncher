import React, { useCallback, useEffect, useRef } from "react";

interface SidebarGameListProps {
    children: React.ReactNode;
    /** Element id of the selected game, kept in view when it changes. */
    selectedId?: string;
}

// How far the games fade at an edge that has more of them past it
const FADE_SIZE = 40;

export default function SidebarGameList({ children, selectedId }: SidebarGameListProps) {
    const scrollRef = useRef<HTMLDivElement>(null);
    const contentRef = useRef<HTMLDivElement>(null);

    // Grow each fade with the distance to its end, so the first and last games are never dimmed.
    // Written straight to the element to keep scrolling free of React renders.
    const updateFade = useCallback(() => {
        const el = scrollRef.current;
        if (!el) return;
        const above = Math.max(0, el.scrollTop);
        const below = Math.max(0, el.scrollHeight - el.clientHeight - el.scrollTop);
        el.style.setProperty("--fade-top", `${Math.min(above, FADE_SIZE)}px`);
        el.style.setProperty("--fade-bottom", `${Math.min(below, FADE_SIZE)}px`);
    }, []);

    // The room changes with the window, and the content with the installed games
    useEffect(() => {
        if (!scrollRef.current || !contentRef.current) return;
        const observer = new ResizeObserver(updateFade);
        observer.observe(scrollRef.current);
        observer.observe(contentRef.current);
        return () => observer.disconnect();
    }, [updateFade]);

    useEffect(() => {
        const el = scrollRef.current;
        const icon = selectedId ? document.getElementById(selectedId) : null;
        if (!el || !icon || !el.contains(icon)) return;
        const view = el.getBoundingClientRect();
        const box = icon.getBoundingClientRect();
        if (box.top < view.top + FADE_SIZE) {
            el.scrollBy({ top: box.top - view.top - FADE_SIZE, behavior: "smooth" });
        } else if (box.bottom > view.bottom - FADE_SIZE) {
            el.scrollBy({ top: box.bottom - view.bottom + FADE_SIZE, behavior: "smooth" });
        }
    }, [selectedId]);

    return (
        <div ref={scrollRef} onScroll={updateFade} className="sidebar-game-list w-full min-h-0 overflow-y-auto overflow-x-hidden scrollbar-none select-none">
            <div ref={contentRef} className="flex flex-col items-center gap-3">
                {children}
            </div>
        </div>
    );
}
