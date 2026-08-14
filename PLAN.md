# Valoric v0 Showcase — RedwoodJS + Rust WASM

## Thesis
Build a deployable RedwoodJS app that compiles the valoric Rust kernel to WASM and exposes it through a TEA-disciplined React frontend: sidebar navigation, chat AI panel, document viewer/editor, and greenfield/brownfield generation with diffing. The GUI IS the product — pentagram-grade systematic output.

## Stack (solved — this repo)
- **Kernel**: `valoric` Rust crate (IR, canonical, emit, scale) → WASM
- **Web**: RedwoodJS (React + TypeScript strict)
- **State**: TEA via Zustand (Model → Update → View)
- **Design**: `ds/tokens.json` → CSS custom properties
- **Deploy**: Vercel (web-first, open)

## Execution Plan

### Phase 1: Project scaffold + WASM bridge
1. Initialize RedwoodJS project in `web/`
2. Compile Rust kernel to WASM (`wasm-pack`)
3. Create TypeScript bindings + TEA store
4. Verify: WASM loads in browser, sample IR renders

### Phase 2: TEA kernel + design system
5. Implement Model/Update/View in Zustand
6. Port `scale.rs` tokens → CSS custom properties
7. Build layout primitives (Stack, Grid, Text, Button) as React components
8. Verify: design tokens render, layout compositing works

### Phase 3: Sidebar + Chat AI panel (TONIGHT deadline)
9. Build sidebar navigation (projects, documents, tools)
10. Build chat AI panel with prompt → IR generation
11. Wire chat to WASM kernel (generate IR from prompt)
12. Verify: user can prompt, see generated document render

### Phase 4: Greenfield + Brownfield + Diffing
13. Greenfield generation (prompt → new document)
14. Brownfield generation (prompt → modify existing)
15. Diffing view (compare document versions)
16. Verify: all three modes work, diffs render

### Phase 5: Polish + Deploy
17. Review packet + visual polish
18. Deploy to Vercel
19. Verify: public URL works, no console errors

## Falsifiers
- ❌ WASM fails to load → kernel not bridged
- ❌ Design tokens missing → generic web page look
- ❌ Chat doesn't generate → no AI seam
- ❌ Sidebar missing → incomplete OS vision
- ❌ Can't deploy → not shareable

## NOT PROVEN (honest)
- Visual quality (user judges)
- AI model quality (depends on provider)
- Mobile responsiveness (deferred)
