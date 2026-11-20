// STORM — reusable pieces of the panel windows (lot P9.2), written with Preact and htm.
// SortableTable: columns with a header that sorts on click (again: reverse order).
// The order of battle tree and the form fields join them with the panels that need them (P9.3, P9.4).
const STORM_UI = (() => {
  const { html, useState } = window.htmPreact;

  /**
   * cols: [{ key, label, sort?: (row) => number|string, cell: (row) => content, cls?: (row) => string }]
   * rows: array; rowKey: (row) => key; onRow: (row) => void; empty: text when there is no row.
   */
  function SortableTable({ cols, rows, rowKey, onRow, rowClass, empty, initial }) {
    const [sort, setSort] = useState(initial || { key: cols[0].key, dir: 1 });
    const col = cols.find((c) => c.key === sort.key && c.sort);
    const cmp = (a, b) => (a < b ? -1 : a > b ? 1 : 0);
    const list = col ? [...rows].sort((a, b) => sort.dir * cmp(col.sort(a), col.sort(b)) || cmp(rowKey(a), rowKey(b))) : rows;
    const head = (c) => {
      if (!c.sort) return html`<th>${c.label}</th>`;
      const on = sort.key === c.key;
      return html`<th class=${on ? 'on' : ''} onClick=${() => setSort({ key: c.key, dir: on ? -sort.dir : 1 })}>${c.label}${on ? (sort.dir > 0 ? ' ▴' : ' ▾') : ''}</th>`;
    };
    return html`<table><thead><tr>${cols.map(head)}</tr></thead><tbody>
      ${list.length ? list.map((r) => html`<tr key=${rowKey(r)} class=${rowClass ? rowClass(r) : ''} onClick=${onRow ? () => onRow(r) : undefined}>${cols.map((c) => html`<td>${c.cell(r)}</td>`)}</tr>`)
        : html`<tr><td colspan=${cols.length} class="empty">${empty || ''}</td></tr>`}</tbody></table>`;
  }

  return { SortableTable };
})();
