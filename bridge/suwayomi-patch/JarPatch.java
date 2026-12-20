import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.zip.*;
import org.objectweb.asm.*;

/** Dumps or patches one method of a class inside a jar. Usage:
 *  dump  <jar> <class> <method> <desc>
 *  patch <jar> <class> <method> <desc> <outDir>   (replace method body with RETURN / no-op)
 */
public class JarPatch {
    public static void main(String[] args) throws Exception {
        String mode = args[0];
        String jar = args[1];
        String cls = args[2];
        String method = args[3];
        String desc = (mode.equals("dump") || mode.equals("patch")) ? args[4] : "*";
        byte[] bytes = null;
        try (ZipFile zf = new ZipFile(jar)) {
            ZipEntry e = zf.getEntry(cls + ".class");
            if (e == null) throw new IllegalStateException("class not found: " + cls);
            try (InputStream in = zf.getInputStream(e)) {
                bytes = in.readAllBytes();
            }
        }
        if (mode.equals("list")) {
            ClassReader cr = new ClassReader(bytes);
            cr.accept(new ClassVisitor(Opcodes.ASM9) {
                @Override
                public MethodVisitor visitMethod(int access, String name, String d, String sig, String[] ex) {
                    if (args.length > 3 && !name.contains(args[3])) return null;
                    System.out.println(name + d + " access=" + access);
                    return null;
                }
            }, 0);
            return;
        }
        if (mode.equals("dump")) {
            ClassReader cr = new ClassReader(bytes);
            cr.accept(new ClassVisitor(Opcodes.ASM9) {
                @Override
                public MethodVisitor visitMethod(int access, String name, String d, String sig, String[] ex) {
                    if (name.equals(method) && (desc.equals("*") || d.equals(desc))) {
                        System.out.println("METHOD " + name + d + " access=" + access + " sig=" + sig);
                        return new MethodVisitor(Opcodes.ASM9) {
                            @Override public void visitCode() { System.out.println("  [code]"); }
                            @Override public void visitInsn(int op) { System.out.println("  insn " + op); }
                            @Override public void visitIntInsn(int op, int operand) { System.out.println("  int " + op + " " + operand); }
                            @Override public void visitVarInsn(int op, int v) { System.out.println("  var " + op + " " + v); }
                            @Override public void visitTypeInsn(int op, String t) { System.out.println("  type " + op + " " + t); }
                            @Override public void visitFieldInsn(int op, String o, String n, String d2) { System.out.println("  field " + op + " " + o + "." + n + " " + d2); }
                            @Override public void visitMethodInsn(int op, String o, String n, String d2, boolean itf) { System.out.println("  call " + op + " " + o + "." + n + d2); }
                            @Override public void visitJumpInsn(int op, Label l) { System.out.println("  jump " + op + " -> " + l); }
                            @Override public void visitLabel(Label l) { System.out.println("  label " + l); }
                            @Override public void visitLineNumber(int line, Label start) { System.out.println("  line " + line); }
                            @Override public void visitTryCatchBlock(Label a, Label b, Label c, String t) { System.out.println("  try " + a + "-" + b + " -> " + c + " " + t); }
                            @Override public void visitMaxs(int x, int y) { System.out.println("  maxs " + x + "," + y); }
                        };
                    }
                    return null;
                }
            }, 0);
        } else if (mode.equals("patch")) {
            String outDir = args[5];
            ClassReader cr = new ClassReader(bytes);
            ClassWriter cw = new ClassWriter(cr, 0);
            ClassVisitor cv = new ClassVisitor(Opcodes.ASM9, cw) {
                @Override
                public MethodVisitor visitMethod(int access, String name, String d, String sig, String[] ex) {
                    if (name.equals(method) && (desc.equals("*") || d.equals(desc))) {
                        MethodVisitor mv = super.visitMethod(access, name, d, sig, ex);
                        mv.visitCode();
                        mv.visitInsn(Opcodes.RETURN);
                        int slots = ((access & Opcodes.ACC_STATIC) == 0) ? 1 : 0;
                        for (Type t : Type.getArgumentTypes(d)) slots += t.getSize();
                        mv.visitMaxs(0, slots);
                        mv.visitEnd();
                        System.out.println("patched " + name + d);
                        return null;
                    }
                    return super.visitMethod(access, name, d, sig, ex);
                }
            };
            cr.accept(cv, 0);
            File out = new File(outDir, cls + ".class");
            out.getParentFile().mkdirs();
            Files.write(out.toPath(), cw.toByteArray());
            System.out.println("wrote " + out);
        }
    }
}
