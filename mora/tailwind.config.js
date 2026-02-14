/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}"],
  theme: {
    extend: {
      colors: {
        memphis: {
          red: "#ff6b6b",
          gold: "#ffd700",
          blue: "#4ecdc4",
          purple: "#a855f7",
          pink: "#ff85a2",
        },
      },
      boxShadow: {
        memphis: "6px 6px 0 #ffd700",
        "memphis-sm": "4px 4px 0 #ffd700",
        "memphis-dark": "4px 4px 0 black",
      },
      fontFamily: {
        sans: [
          "Inter",
          "system-ui",
          "-apple-system",
          "BlinkMacSystemFont",
          "Segoe UI",
          "sans-serif",
        ],
      },
    },
  },
  plugins: [],
};
