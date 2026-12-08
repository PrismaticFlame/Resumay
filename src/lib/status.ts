export const STATUS = {
    drafting:     { label: "Drafting",     fg: "var(--st-drafting-fg)",     bg: "var(--st-drafting-bg)" },
    applied:      { label: "Applied",      fg: "var(--st-applied-fg)",      bg: "var(--st-applied-bg)" },
    interviewing: { label: "Interviewing", fg: "var(--st-interviewing-fg)", bg: "var(--st-interviewing-bg)" },
    offer:        { label: "Offer",        fg: "var(--st-offer-fg)",        bg: "var(--st-offer-bg)" },
    rejected:     { label: "Rejected",     fg: "var(--st-rejected-fg)",     bg: "var(--st-rejected-bg)" },
};
export const FALLBACK = { label: "", fg: "#374151", bg: "#E5E7EB"}

export const USES = {
    used:    { label: "Used",   fg: "#115E59", bg: "#CCFBF1" },
    unused:  { label: "Unused", fg: "#374151", bg: "#E5E7EB" },
}

export const WORKTYPE = {
    remote:   { label: "Remote",  fg: "var(--wm-remote-fg)",  bg: "var(--wm-remote-bg)"  },
    hybrid:   { label: "Hybrid",  fg: "var(--wm-hybrid-fg)",  bg: "var(--wm-hybrid-bg)"  },
    on_site:  { label: "On-Site", fg: "var(--wm-on_site-fg)", bg: "var(--wm-on_site-bg)" },
}