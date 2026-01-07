export type Uuid = string;

export enum FileType {
    Scene = "scene",
    Chapter = "chapter",
    Part = "part",
    Note = "note",
    Research = "research",
    Character = "character",
    Place = "place",
}

export enum NodeStatus {
    Ok = "Ok",
    Missing = "Missing",
    Ghost = "Ghost",
}

export interface TreeNode {
    mId: Uuid;
    mTitle: String; // Note: Rust uses camelCase now in JSON because I didn't verify #[serde(rename_all...)] on TreeNode. 
    // Wait, let me check tree.rs again.
    // TreeNode has NO #[serde(rename_all...)] and fields are mId, mTitle...
    // So JSON keys will be "mId", "mTitle"...
    // BUT FileType HAS #[serde(rename_all = "snake_case")]
    // NodeStatus HAS #[derive(Serialize)] but NO rename_all.

    // So:
    // TreeNode: { mId: "...", mTitle: "...", mPath: ..., mType: "scene", mStatus: "Ok", mChildren: [] }
    // Wait, NodeStatus enum variants are "Ok", "Missing", "Ghost" by default serde behavior?

    mPath: string | null;
    mType: FileType;
    mStatus: NodeStatus;
    mChildren: TreeNode[];
}
