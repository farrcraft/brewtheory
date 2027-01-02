/**
 * The UI's calculation rule (SPEC-0002 AC-30): the UI does no arithmetic, rounding, or number parsing, because all of that
 * happens in the core. `eslint.config.js` turns this into the ESLint rule `boundary/no-arithmetic`.
 *
 * It can't tell a quantity from a pixel, so it rejects both. Code that measures the screen or counts something disables the
 * rule in place and says why. Comparing numbers is allowed.
 */
import type { Rule } from "eslint";
import ts from "typescript";

/** Globals that calculate, round, or read numbers. */
const GLOBALS = new Set(["Math", "Number", "BigInt", "parseFloat", "parseInt"]);

/** The same as members, such as `window.parseFloat`, and what rounds or reads a number by itself. */
const MEMBERS = new Set([
  ...GLOBALS,
  "NumberFormat",
  "toExponential",
  "toFixed",
  "toLocaleString",
  "toPrecision",
  "valueAsNumber",
]);

const ARITHMETIC = new Set(["-", "*", "/", "%", "**"]);

const ADVICE =
  "the core calculates, rounds, and reads numbers, not the UI (SPEC-0002 AC-30). For pixels or a counter, disable this rule with a reason";

/** What typescript-eslint adds to the parser's services. */
interface TypeServices {
  getTypeAtLocation(node: unknown): ts.Type;
}

/** Whether every value of a type is a number. */
function isNumeric(type: ts.Type): boolean {
  if (type.isUnion()) return type.types.every(isNumeric);
  return (type.flags & (ts.TypeFlags.NumberLike | ts.TypeFlags.BigIntLike)) !== 0;
}

export const noArithmetic: Rule.RuleModule = {
  meta: { type: "problem", schema: [], messages: { found: `\`{{what}}\`: ${ADVICE}` } },
  create(context) {
    const { sourceCode } = context;
    const services = sourceCode.parserServices as unknown as TypeServices;
    const report = (node: Rule.Node, what: string) => {
      context.report({ node, messageId: "found", data: { what } });
    };
    /** A `+` joins texts too, which is fine. */
    const adds = (...operands: unknown[]) => operands.every((each) => isNumeric(services.getTypeAtLocation(each)));

    return {
      BinaryExpression(node) {
        if (ARITHMETIC.has(node.operator) || (node.operator === "+" && adds(node.left, node.right))) {
          report(node, node.operator);
        }
      },
      AssignmentExpression(node) {
        const operator = node.operator.slice(0, -1);
        if (ARITHMETIC.has(operator) || (operator === "+" && adds(node.left, node.right))) report(node, node.operator);
      },
      UpdateExpression(node) {
        report(node, node.operator);
      },
      UnaryExpression(node) {
        // A negative number is only a number, such as a tabIndex of -1.
        const isNumber = node.operator === "-" && node.argument.type === "Literal";
        if ((node.operator === "-" && !isNumber) || node.operator === "+") report(node, node.operator);
      },
      Identifier(node) {
        if (GLOBALS.has(node.name) && sourceCode.isGlobalReference(node)) report(node, node.name);
      },
      MemberExpression(node) {
        const { property } = node;
        const name = property.type === "Identifier" && !node.computed ? property.name : null;
        const text = property.type === "Literal" ? property.value : name;
        if (typeof text === "string" && MEMBERS.has(text)) report(node, text);
      },
    };
  },
};
