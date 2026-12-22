export default function Frame(props: { children?: any }) {
  return (
    <article className="frame">
      <header>
        <h2>Frame</h2>
      </header>
      <div className="body">
        <div className="inner">{props.children}</div>
      </div>
    </article>
  );
}
