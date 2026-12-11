import {readFileSync} from 'node:fs';
const probe=readFileSync(new URL('./review-cases.txt',import.meta.url),'utf8');
export default {plugins:[{name:'review',enforce:'pre',transform(code,id){
 if(id.endsWith('/useTrackMaster.integration.test.tsx'))return code.replace('  it("analyses the song again when the window becomes active',probe+'\n  it("analyses the song again when the window becomes active');
}}],esbuild:{jsx:'automatic'},test:{environment:'jsdom',globals:true,setupFiles:['./src/test-setup.ts'],include:['src/hooks/useTrackMaster.integration.test.tsx']}};
