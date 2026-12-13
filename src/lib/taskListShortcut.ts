import { Extension, InputRule } from "@tiptap/core";

/**
 * Taper `- ` crée une puce, puis `[ ] ` ne faisait rien dans cette puce (TaskList ne réagit qu'en début
 * de paragraphe hors liste). Cette règle convertit l'élément de liste à puces en case à cocher :
 * `- [ ] ` et `- [x] ` donnent donc une checklist, comme en Markdown.
 */
export const TaskListFromBullet = Extension.create({
  name: "taskListFromBullet",

  addInputRules() {
    return [
      new InputRule({
        find: /^\[([ xX]?)\]\s$/,
        handler: ({ state, range, match, chain }) => {
          const $from = state.doc.resolve(range.from);
          let inBulletList = false;
          for (let d = $from.depth; d > 0; d--) {
            if ($from.node(d).type.name === "bulletList") {
              inBulletList = true;
              break;
            }
          }
          if (!inBulletList) return null; // le comportement standard de TaskList s'applique

          const checked = match[1]?.toLowerCase() === "x";
          chain()
            .deleteRange(range)
            .liftListItem("listItem")
            .toggleTaskList()
            .updateAttributes("taskItem", { checked })
            .run();
        },
      }),
    ];
  },
});
