import React from "react";
export const App = ({ items }: { items: string[] }) => (
  <ul className="x">
    {items.map((i) => <li key={i}>{i}</li>)}
    <>fragment</>
  </ul>
);
