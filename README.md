# Digital Hairclip

Rust code for [LilyGo T-Display S3](https://lilygo.cc/en-us/products/t-display-s3).

---

### Project layout

- `firmware/`: code for the board
- `sim/`: desktop simulator
- `screens/`: drawing code shared by firmware and simulator

### How to run

- Board: `cd firmware && cargo run --release` (needs the `espup` toolchain)
- Simulator: `cd sim && cargo run --release` (needs SDL2; arrow keys switch screens)

---

To-Do:
- [ ] Add more different types of screens (moods, pictures, etc.)
- [ ] Replace text-based screens into customizable pixel screens
- [x] Refactor/Optimize the code
- [ ] Create a separate application for customizing the display

---

**Sources / Inspiration:**
- [Instagram post by *meshtimes*](https://www.instagram.com/p/Dc4BP3HNpJX/)
- [Guide by *Schematik*](https://www.schematik.io/blog/digital-hair-clip)

