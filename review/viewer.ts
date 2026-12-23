/**
 * The review page's viewer (CHK-9): lists the sampled parts, each under its LDraw category (PGE-3), in
 * groups that open and close (PGE-6), and draws the chosen one with three.js, its shape from its GLB, its
 * connection points as markers, a tube point's in a color of its own (PGE-1), and, when asked, its solid
 * grid. It lists the sampled joints after them, and draws the chosen one turned to each of its stops
 * (VER-4), or put together, for a tire on its wheel and glass in its frame (PAG-1). Above the list it says
 * what the build found that its rules for tubes do not cover (TUB-5). Every text from the sources goes into
 * the page as text, never as HTML.
 * `npm run viewer` bundles this file and three.js into the one script the `build` command puts in the page.
 */

/*! The meshopt decoder, part of meshoptimizer: Copyright (C) 2016-2026, by Arseny Kapoulkine. MIT License. */

import {
  Box3,
  BoxGeometry,
  BufferGeometry,
  Color,
  DirectionalLight,
  Group,
  HemisphereLight,
  InstancedMesh,
  Line,
  LineBasicMaterial,
  LineSegments,
  type Material,
  Matrix4,
  Mesh,
  MeshBasicMaterial,
  MeshStandardMaterial,
  type Object3D,
  PerspectiveCamera,
  Scene,
  SphereGeometry,
  Vector3,
  WebGLRenderer,
} from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { MeshoptDecoder } from "three/addons/libs/meshopt_decoder.module.js";

import type { Data } from "./types/data.type.ts";
import type { DrawnColor } from "./types/drawn-color.type.ts";
import type { GridCubes } from "./types/grid-cubes.type.ts";
import type { Joint } from "./types/joint.type.ts";
import type { Part } from "./types/part.type.ts";
import type { Point } from "./types/point.type.ts";
import type { Pose } from "./types/pose.type.ts";

import { outerCubes, readGrid, unpack } from "./files.ts";
import { findLines } from "./finds.ts";
import { headingOf, listGroups } from "./list.ts";
import { pointColor, pointsNote } from "./points.ts";

/** LDraw's main color, which a part takes from where it is used. */
const MAIN = 16;
/** LDraw's edge color, the edge color of the main color. */
const EDGE = 24;
/** The color the main color is drawn in: Light Bluish Gray. */
const MAIN_SHOWN = 71;
/** How opaque the shape is drawn while its solid grid is shown inside it. */
const SEE_THROUGH = 0.2;
/** The most cubes of a grid drawn at once. */
const MOST_CUBES = 300_000;
/** How long a connection point's axis is drawn, in LDU. */
const AXIS_LENGTH = 8;
/** The color a joint's second half is drawn in where it has the main color, to tell it from the first. */
const SECOND_HALF = 0x4a90d9;

/**
 * The page's element with `id`.
 *
 * @param id - The element's id.
 * @returns The element.
 * @throws When the page has no such element.
 */
function element(id: string): HTMLElement {
  const found = document.getElementById(id);
  if (!found) {
    throw new Error(`the page has no #${id}`);
  }
  return found;
}

/**
 * A new element holding `text` as text.
 *
 * @param tag - The element's tag.
 * @param text - Its text.
 * @returns The element.
 */
function text<K extends keyof HTMLElementTagNameMap>(tag: K, text: string): HTMLElementTagNameMap[K] {
  const made = document.createElement(tag);
  made.textContent = text;
  return made;
}

/** What the page holds. */
const data = JSON.parse(element("data").textContent ?? "") as Data;
/** The color table, by number. */
const colors = new Map(data.colors.map((color) => [color.code, color]));
/** The color the main color is drawn in, and its edge color. */
const main = colors.get(MAIN_SHOWN) ?? { code: MAIN, value: "#a0a5a9", edge: "#333333", alpha: 255 };

/** Where the part is drawn. */
const view = element("view");
/** Draws the scene into `view`. */
const renderer = new WebGLRenderer({ antialias: true });
renderer.setPixelRatio(window.devicePixelRatio);
view.append(renderer.domElement);
/** What is drawn: the lights, the camera and the part shown. */
const scene = new Scene();
scene.background = new Color(0xf4f4f4);
scene.add(new HemisphereLight(0xffffff, 0x808080, 2));
/** The camera the owner turns around the part. */
const camera = new PerspectiveCamera(40, 1, 1, 100_000);
/** A light that moves with the camera, so the side looked at is lit. */
const light = new DirectionalLight(0xffffff, 1.5);
light.position.set(1, 2, 3);
camera.add(light);
scene.add(camera);
/** Turns, moves and zooms the camera with the mouse. */
const controls = new OrbitControls(camera, renderer.domElement);
/** The part shown: turned so LDraw's -y is up. */
const shown = new Group();
shown.rotation.x = Math.PI;
scene.add(shown);
/** Reads a GLB, decoding its meshopt compression. */
const loader = new GLTFLoader().setMeshoptDecoder(MeshoptDecoder);

/** Sizes the drawing to its box. */
function resize(): void {
  const { clientWidth: width, clientHeight: height } = view;
  renderer.setSize(width, height);
  camera.aspect = width / Math.max(height, 1);
  camera.updateProjectionMatrix();
}
new ResizeObserver(resize).observe(view);
renderer.setAnimationLoop(() => {
  controls.update();
  renderer.render(scene, camera);
});

/**
 * The color a material named `ldraw:<number>` is drawn in.
 *
 * @param name - The material's name.
 * @param line - Whether the material draws edge lines.
 * @returns The color, and how opaque it is from 0 to 1.
 */
function colorOf(name: string, line: boolean): DrawnColor {
  const code = Number(name.replace("ldraw:", ""));
  if (code === EDGE) {
    return { color: main.edge, opacity: 1 };
  }
  const color = code === MAIN ? main : colors.get(code);
  if (!color) {
    return { color: line ? main.edge : main.value, opacity: 1 };
  }
  return { color: color.value, opacity: color.alpha / 255 };
}

/**
 * Colors each material of a shape from the color table, as plastic: glTF takes a material with no
 * metalness given as metal, which draws dark with no surroundings to reflect.
 *
 * @param shape - The shape, as the GLTF loader gives it.
 */
function paint(shape: Object3D): void {
  shape.traverse((object) => {
    if (object instanceof Mesh || object instanceof LineSegments) {
      const material = object.material as MeshStandardMaterial | LineBasicMaterial;
      const { color, opacity } = colorOf(material.name, object instanceof LineSegments);
      material.color.set(color);
      material.opacity = opacity;
      material.transparent = opacity < 1;
      material.userData.opacity = opacity;
      if (material instanceof MeshStandardMaterial) {
        material.metalness = 0;
        material.roughness = 0.5;
      }
    }
  });
}

/**
 * Draws the shape see-through, so the solid grid inside it shows, or as it was.
 *
 * @param shape - The shape.
 * @param through - Whether to draw it see-through.
 */
function seeThrough(shape: Object3D, through: boolean): void {
  shape.traverse((object) => {
    const material = object instanceof Mesh ? (object.material as MeshStandardMaterial) : null;
    const opacity: unknown = material?.userData.opacity;
    if (material && typeof opacity === "number") {
      material.opacity = through ? Math.min(opacity, SEE_THROUGH) : opacity;
      material.transparent = material.opacity < 1;
      material.depthWrite = !through;
    }
  });
}

/**
 * Markers for a part's connection points: a ball at each, and a line along its axis, the y axis of its
 * orientation as LDCad gives it, colored by its gender, or as a tube point.
 *
 * @param points - The points.
 * @returns The markers.
 */
function markers(points: Point[]): Group {
  const group = new Group();
  const ball = new SphereGeometry(1.5, 12, 8);
  for (const point of points) {
    const color = pointColor(point);
    const at = new Vector3(...point.position);
    const marker = new Mesh(ball, new MeshBasicMaterial({ color, depthTest: false }));
    marker.position.copy(at);
    marker.renderOrder = 2;
    const turn = point.orientation;
    const axis = new Vector3(turn[1], turn[4], turn[7]).normalize();
    const end = at.clone().addScaledVector(axis, AXIS_LENGTH);
    const line = new Line(
      new BufferGeometry().setFromPoints([at, end]),
      new LineBasicMaterial({ color, depthTest: false }),
    );
    line.renderOrder = 2;
    group.add(marker, line);
  }
  return group;
}

/**
 * The solid grid's outer cubes, see-through, and how many of them are drawn of how many.
 *
 * @param packed - The grid's file, gzipped, in base64.
 * @returns The cubes, and a note when not all are drawn.
 */
async function gridCubes(packed: string): Promise<GridCubes> {
  const { centers, count } = outerCubes(readGrid(await unpack(packed)), MOST_CUBES);
  const drawn = centers.length / 3;
  const cubes = new InstancedMesh(
    new BoxGeometry(1, 1, 1),
    new MeshBasicMaterial({ color: 0xff8000, transparent: true, opacity: 0.35, depthWrite: false }),
    drawn,
  );
  const place = new Matrix4();
  for (let at = 0; at < drawn; at++) {
    cubes.setMatrixAt(at, place.makeTranslation(centers[3 * at], centers[3 * at + 1], centers[3 * at + 2]));
  }
  cubes.renderOrder = 1;
  const note = drawn < count ? `${drawn} of its ${count} outer cubes drawn` : `${count} outer cubes`;
  return { cubes, note };
}

/** Frees what the part shown holds, and takes it off. */
function clear(): void {
  shown.traverse((object) => {
    if (object instanceof Mesh || object instanceof Line) {
      object.geometry.dispose();
      (object.material as Material).dispose();
    }
  });
  shown.clear();
}

/** Points the camera at the part shown, from above and in front. */
function frame(): void {
  const box = new Box3().setFromObject(shown);
  if (box.isEmpty()) {
    return;
  }
  const center = box.getCenter(new Vector3());
  const radius = Math.max(box.getSize(new Vector3()).length() / 2, 10);
  camera.position.copy(center).add(new Vector3(1, 0.8, 1.4).normalize().multiplyScalar(radius * 3));
  camera.near = radius / 100;
  camera.far = radius * 100;
  camera.updateProjectionMatrix();
  controls.target.copy(center);
}

/** How many times a part or a joint was chosen: what loads after another was chosen is dropped. */
let shows = 0;

/**
 * Adds a switch for the part's solid grid to `header`. The grid's cubes are found the first time it
 * is switched on.
 *
 * @param header - Where the switch goes.
 * @param packed - The grid's file, gzipped, in base64.
 * @param showing - Which call of `show` the grid is for.
 */
function gridSwitch(header: HTMLElement, packed: string, showing: number): void {
  const toggle = document.createElement("input");
  toggle.type = "checkbox";
  const label = text("label", " Show the solid grid");
  label.prepend(toggle);
  header.append(label);
  let cubes: Promise<InstancedMesh | null> | null = null;
  toggle.addEventListener("change", () => {
    cubes ??= gridCubes(packed).then(
      ({ cubes: made, note }) => {
        label.append(` (${note})`);
        if (showing === shows) {
          shown.add(made);
        }
        return made;
      },
      (error: unknown) => {
        toggle.checked = false;
        toggle.disabled = true;
        if (showing === shows) {
          header.append(text("p", `The solid grid did not load: ${String(error)}`));
        }
        return null;
      },
    );
    void cubes.then((made) => {
      if (!made || showing !== shows) {
        return;
      }
      made.visible = toggle.checked;
      seeThrough(shown, toggle.checked);
    });
  });
}

/**
 * Shows `part`: its name, description and category, why it is in the sample and any output it lacks,
 * then its shape, its connection points and a switch for its solid grid.
 *
 * @param part - The part.
 */
async function show(part: Part): Promise<void> {
  const showing = ++shows;
  clear();
  const header = element("part");
  header.replaceChildren(
    text("h1", `${part.name}: ${part.description}`),
    text("p", `${part.category}. In the sample: ${part.why.join("; ")}.`),
    ...Object.entries(part.missing).map(([output, reason]) => text("p", `No ${output}: ${reason}.`)),
  );
  if (part.points) {
    header.append(text("p", pointsNote(part.points)));
    shown.add(markers(part.points));
  }
  if (part.grid) {
    gridSwitch(header, part.grid, showing);
  }
  if (part.shape) {
    try {
      const shape = await load(part.shape);
      if (showing !== shows) {
        return;
      }
      shown.add(shape);
    } catch (error) {
      if (showing === shows) {
        header.append(text("p", `The shape did not load: ${String(error)}`));
      }
    }
  }
  frame();
}

/**
 * Reads a shape and colors it.
 *
 * @param packed - The GLB, gzipped, in base64.
 * @returns The shape.
 */
async function load(packed: string): Promise<Object3D> {
  const bytes = await unpack(packed);
  const gltf = await loader.parseAsync(bytes.buffer as ArrayBuffer, "");
  paint(gltf.scene);
  return gltf.scene;
}

/**
 * Where a pose puts a joint's second half.
 *
 * @param pose - The pose.
 * @returns The half's place, as three.js takes it.
 */
function placeOf(pose: Pose): Matrix4 {
  const turn = pose.rotation;
  const moved = pose.position;
  // Row by row, as a pose gives its rotation.
  return new Matrix4().set(
    turn[0], turn[1], turn[2], moved[0],
    turn[3], turn[4], turn[5], moved[1],
    turn[6], turn[7], turn[8], moved[2],
    0, 0, 0, 1,
  );
}

/**
 * A joint's second half, in blue where it has the main color, in a group that a pose moves.
 *
 * @param joint - The joint, which says whether the half is see-through.
 * @param shape - The half's shape.
 * @returns The group.
 */
function secondHalf(joint: Joint, shape: Object3D): Group {
  shape.traverse((object) => {
    if (object instanceof Mesh && (object.material as Material).name === `ldraw:${MAIN}`) {
      (object.material as MeshStandardMaterial).color.set(SECOND_HALF);
    }
  });
  if (joint.see_through) {
    seeThrough(shape, true);
  }
  const half = new Group();
  half.matrixAutoUpdate = false;
  half.add(shape);
  return half;
}

/**
 * What the page says of a joint: its parts, what it is, why it is in the sample and how its second half is
 * drawn.
 *
 * @param joint - The joint.
 * @returns The heading and its lines.
 */
function aboutJoint(joint: Joint): HTMLElement[] {
  const color = joint.see_through ? "blue, see-through" : "blue";
  return [
    text("h1", joint.parts.join(" with ")),
    text("p", joint.about),
    text("p", `In the sample: ${joint.why}. The second part is drawn in ${color}.`),
  ];
}

/**
 * Shows `joint`: what it is and why it is in the sample, then its two halves, the second in blue, and
 * see-through when the joint says so, with a button for each of its stops.
 *
 * @param joint - The joint.
 */
async function showJoint(joint: Joint): Promise<void> {
  const showing = ++shows;
  clear();
  const header = element("part");
  header.replaceChildren(...aboutJoint(joint));
  try {
    const [first, second] = await Promise.all(joint.parts.map((name) => load(data.joint_shapes[name])));
    if (showing !== shows) {
      return;
    }
    const half = secondHalf(joint, second);
    shown.add(first, half);
    const buttons = joint.poses.map((pose) => {
      const button = text("button", pose.label);
      button.addEventListener("click", () => {
        half.matrix.copy(placeOf(pose));
        half.matrixWorldNeedsUpdate = true;
      });
      return button;
    });
    header.append(...buttons);
    buttons[0]?.click();
  } catch (error) {
    if (showing === shows) {
      header.append(text("p", `The joint did not load: ${String(error)}`));
    }
  }
  frame();
}

/**
 * The files the draft release must hold, to check the draft against before publishing it.
 *
 * @returns The list, after a line saying what it is.
 */
function assetList(): HTMLElement {
  const section = document.createElement("section");
  const items = document.createElement("ul");
  items.append(
    ...data.assets.map((asset) => text("li", asset.sha256 ? `${asset.name}, SHA-256 ${asset.sha256}` : asset.name)),
  );
  section.append(text("p", `The draft release holds these ${data.assets.length} files and no others:`), items);
  return section;
}

/**
 * What the build found that its rules for tubes do not cover, for the owner to decide on before publishing
 * the draft (TUB-5).
 *
 * @returns The finds, after a line saying what they are, or nothing when the build found none.
 */
function findsList(): HTMLElement[] {
  const lines = findLines(data.tube_finds);
  if (lines.length === 0) {
    return [];
  }
  const section = document.createElement("section");
  const items = document.createElement("ul");
  items.append(...lines.map((line) => text("li", line)));
  section.append(
    text("p", "The build found what its rules for tubes do not cover. Decide on each before publishing:"),
    items,
  );
  return [section];
}

/**
 * The two controls that stand right above the first heading (PGE-8): one opens every group, and one leaves
 * open only the group that holds the button of what is shown.
 *
 * @param groups - The list's groups.
 * @returns The controls, side by side.
 */
function groupControls(groups: HTMLDetailsElement[]): HTMLElement {
  const all = text("button", "Open every group");
  all.addEventListener("click", () => {
    for (const group of groups) {
      group.open = true;
    }
  });
  const one = text("button", "Leave open only the group of what is shown");
  one.addEventListener("click", () => {
    for (const group of groups) {
      group.open = group.querySelector("button[aria-current]") !== null;
    }
  });
  const both = document.createElement("p");
  both.className = "groups";
  both.append(all, one);
  return both;
}

/**
 * Lists the files the draft release must hold and what the build found of tubes, then the two controls for
 * the groups, then the groups: one for each category, with its parts, and one for the joints, each a heading
 * the browser opens and closes with a button under it for each part or joint, which shows it. Only the first
 * group starts open, and the page shows what its first button names.
 */
function list(): void {
  document.title = `Part data ${data.version}: review of ${data.parts.length} parts and ${data.joints.length} joints`;
  const nav = element("parts");
  const buttons: HTMLButtonElement[] = [];
  /**
   * Makes a button for the list, which shows what it names when pressed and marks itself as the one shown.
   *
   * @param name - The button's name.
   * @param notes - What to say under the name.
   * @param open - Shows what the button names.
   * @returns The button.
   */
  const add = (name: string, notes: string[], open: () => Promise<void>): HTMLButtonElement => {
    const button = text("button", name);
    button.append(...notes.map((note) => text("small", note)));
    button.addEventListener("click", () => {
      for (const other of buttons) {
        other.removeAttribute("aria-current");
      }
      button.setAttribute("aria-current", "true");
      void open();
    });
    buttons.push(button);
    return button;
  };
  const groups = listGroups(data.parts, data.joints).map((group) => {
    const details = document.createElement("details");
    details.open = group.open;
    const summary = document.createElement("summary");
    summary.append(text("h3", headingOf(group)));
    details.append(
      summary,
      ...group.parts.map((part) => add(part.name, [part.description, part.why.join("; ")], () => show(part))),
      ...group.joints.map((joint) => add(joint.parts.join(" with "), [joint.about, joint.why], () => showJoint(joint))),
    );
    return details;
  });
  nav.replaceChildren(text("h2", document.title), assetList(), ...findsList(), groupControls(groups), ...groups);
  buttons[0]?.click();
}

list();
