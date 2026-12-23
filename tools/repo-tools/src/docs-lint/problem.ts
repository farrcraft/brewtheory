export interface Problem {
  /** Repo-relative path with `/` separators. */
  file: string;
  line: number;
  message: string;
}
